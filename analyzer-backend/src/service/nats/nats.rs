use crate::core::models::AppState;
use crate::errors::AppError;
use crate::service::nats::events::{NatsBotRequestEvent, NatsBotResponseEvent};
use crate::service::nats::nats_handlers::nats_bot_move;
use async_nats::ConnectOptions;
use async_nats::jetstream;
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::jetstream::{AckKind, Context};
use bytes::Bytes;
use futures_util::StreamExt;
use std::env;
use std::sync::Arc;
use std::time::Duration;

pub async fn run_nats(state: AppState) -> Result<(), async_nats::Error> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(env::var("NATS_URL").expect("Incorrect NATS_URL (.env)"))
        .await?;
    let jetstream: Context = jetstream::new(client);
    let consumer: PullConsumer = jetstream
        .get_consumer_from_stream("engine_worker", "CHESS")
        .await?;
    let mut messages = consumer.messages().await?;
    while let Some(item) = messages.next().await {
        let msg = match item {
            Ok(msg) => msg,
            Err(e) => {
                eprintln!("Ошибка получения из JetStream: {e}");
                continue;
            }
        };
        eprintln!(
            "Получено сообщение: subject={}, payload={:?}",
            msg.subject,
            String::from_utf8_lossy(&msg.payload)
        );
        let output: Outcome =
            match process_message(msg.subject.as_str(), &msg.payload, Arc::clone(&state)).await {
                Err(e) => {
                    eprintln!("Невалидное входящее сообщение {e}");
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
enum Outcome {
    Reply {
        subject: String,
        payload: NatsBotResponseEvent,
    },
    Terminate,
}

async fn process_message(subject: &str, msg: &[u8], state: AppState) -> Result<Outcome, AppError> {
    let response: Outcome = match subject {
        subj if subj.ends_with(".analysis") => {
            eprintln!("analysis пока не реализован, subject={subj}");
            Outcome::Terminate
        }
        subj if subj.eq("chess.engine.request") => {
            let request = serde_json::from_slice::<NatsBotRequestEvent>(msg)
                .map_err(|e| AppError::InvalidNatsRequest(format!("Невалидный запрос {e}")))?;
            let result: NatsBotResponseEvent = nats_bot_move(state, request).await;
            let subject_response = "chess.engine.response".to_string();

            Outcome::Reply {
                payload: result,
                subject: subject_response,
            }
        }
        _other => {
            eprintln!("Неизвестный subject, terminated: {subject}");
            Outcome::Terminate
        }
    };
    Ok(response)
}
pub async fn publish_message(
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
    // Проверка: подтвердил ли Jetstream, то, что сообщение опубликовалось
    ack_future.await.map_err(|e| {
        AppError::NatsError(format!(
            "NATS не подтвердил получение сообщения: id: {}, err: {}",
            msg_id, e
        ))
    })?;

    Ok(())
}

async fn ack(msg: &jetstream::Message, kind: AckKind) {
    if let Err(e) = msg.ack_with(kind).await {
        eprintln!("Не удалось подтвердить сообщение ({kind:?}): {e}");
    }
}
