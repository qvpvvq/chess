use super::events::NatsBotResponseExt;
use crate::core::models::AppState;
use crate::service::nats::nats_handlers::nats_bot_move;
use async_nats::ConnectOptions;
use async_nats::jetstream;
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::jetstream::{AckKind, Context};
use bytes::Bytes;
use contracts::errors::AppError;
use contracts::{NatsBotRequestEvent, NatsBotResponseEvent};
use futures_util::StreamExt;
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};

pub async fn run_nats(state: AppState, nats_url: String) -> Result<(), AppError> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(nats_url) // УБРАТь. ПЕРЕНЕСТИ В Main и передать сюда!!!
        .await
        .map_err(|e| AppError::NatsError(format!("failed to connect nats: {e}")))?;
    let jetstream: Context = jetstream::new(client);
    const MAX_DELAY: u64 = 30;
    let mut attempt: u16 = 0;
    let mut con_delay: u64 = 1;

    loop {
        let started = tokio::time::Instant::now();
        let reason: String = match consume(&jetstream, &state).await {
            Ok(()) => "Поток натса накрылся".to_string(),
            Err(AppError::EngineError(e)) => {
                error!("Stockfish is dead. {e}");
                return Err(AppError::EngineError(e));
            }
            Err(e) => e.to_string(),
        };
        if started.elapsed() > Duration::from_secs(30) {
            attempt = 0;
            con_delay = 1;
        }
        attempt = attempt.saturating_add(1);
        tracing::warn!(
            "Failed to connect to consumer: {reason}, attempt {attempt}. retry in {con_delay}s"
        );
        tokio::time::sleep(Duration::from_secs(con_delay)).await;
        con_delay = (con_delay * 2).min(MAX_DELAY);
    }
}
enum Outcome {
    Reply {
        subject: String,
        payload: NatsBotResponseEvent,
    },
    Terminate,
}

async fn process_message(subject: &str, msg: &[u8], state: AppState) -> Result<Outcome, AppError> {
    let response: Outcome = match subject {
        subj if subj.starts_with("chess.engine.analysis") => {
            warn!("analysis not realised yet, terminated: {subj}");
            Outcome::Terminate
        }
        subj if subj.starts_with("chess.engine.request") => {
            let request = serde_json::from_slice::<NatsBotRequestEvent>(msg)
                .map_err(|e| AppError::InvalidNatsRequest(format!("Невалидный запрос {e}")))?;
            let subject_response = format!("chess.engine.response.{}", request.game_id.as_str());
            let result: NatsBotResponseEvent = nats_bot_move(state, request).await?;

            Outcome::Reply {
                payload: result,
                subject: subject_response,
            }
        }
        _other => {
            warn!("Неизвестный subject, terminated: {subject}");
            Outcome::Terminate
        }
    };
    Ok(response)
}
async fn publish_message(
    msg: NatsBotResponseEvent,
    jetstream: &Context,
    subject: String,
) -> Result<(), AppError> {
    let msg_id = msg.game_id();
    let msg_version = msg.version();
    let payload = Bytes::from(serde_json::to_vec(&msg)?);
    // Проверка: опубликовано ли сообщение в поток
    let ack_future = jetstream
        .publish(subject.clone(), payload)
        .await
        .map_err(|e| {
            AppError::NatsError(format!(
                "Не удалось опубликовать сообщение: id: {}, version: {}, subject: {}, err = {}",
                msg_id, msg_version, subject, e
            ))
        })?;
    tracing::info!("Ответ с id: {msg_id} опубликован в {subject}");
    // Проверка: подтвердил ли Jetstream, то, что сообщение опубликовалось
    ack_future.await.map_err(|e| {
        AppError::NatsError(format!(
            "NATS не подтвердил получение сообщения: id: {}, err: {}",
            msg_id, e
        ))
    })?;
    tracing::info!("Jetstream подтвердил получение id: {msg_id}");

    Ok(())
}
async fn consume(jetstream: &Context, state: &AppState) -> Result<(), AppError> {
    let consumer: PullConsumer = jetstream
        .get_consumer_from_stream("engine_worker", "CHESS")
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get consumer: {e}")))?;
    tracing::info!("Listening NATS on stream CHESS, engine_worker");
    let mut messages = consumer
        .messages()
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get messages from consumer: {e}")))?;
    while let Some(item) = messages.next().await {
        let msg = match item {
            Ok(msg) => msg,
            Err(e) => {
                warn!("failed to get message: {e}");
                continue;
            }
        };
        info!(
            "Получено сообщение: subject={}, payload={:?}",
            msg.subject,
            String::from_utf8_lossy(&msg.payload)
        );
        let output: Outcome =
            match process_message(msg.subject.as_str(), &msg.payload, Arc::clone(&state)).await {
                Err(AppError::EngineError(e)) => {
                    ack(&msg, AckKind::Nak(None)).await;
                    return Err(AppError::EngineError(e));
                }
                Err(e) => {
                    warn!("Invalid incoming message: {e}");
                    ack(&msg, AckKind::Term).await;
                    continue;
                }
                Ok(output) => output,
            };
        match output {
            Outcome::Reply { subject, payload } => {
                match publish_message(payload, &jetstream, subject).await {
                    Ok(()) => ack(&msg, AckKind::Ack).await,
                    Err(e) => {
                        let delivered = msg.info().map(|i| i.delivered).unwrap_or(1);
                        if delivered >= 3 {
                            tracing::error!("{e}");
                            ack(&msg, AckKind::Term).await
                        } else {
                            ack(&msg, AckKind::Nak(Some(Duration::from_secs(5)))).await;
                        }
                    }
                }
            }
            Outcome::Terminate => ack(&msg, AckKind::Term).await,
        }
    }
    Ok(())
}
async fn ack(msg: &jetstream::Message, kind: AckKind) {
    if let Err(e) = msg.ack_with(kind).await {
        warn!("Не удалось подтвердить сообщение ({kind:?}): {e}");
    }
}
