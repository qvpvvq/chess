use super::events::NatsBotResponseExt;
use super::get_jetstream;
use crate::core::models::AppState;
use crate::service::nats::nats_handlers::nats_bot_move;
use async_nats::jetstream;
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::jetstream::{AckKind, Context};
use bytes::Bytes;
use chess_core::AppError;
use contracts::{NatsBotRequestEvent, NatsBotResponseEvent};
use futures_util::StreamExt;
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, error, info, warn};

pub async fn run_nats(state: AppState, nats_url: String) -> Result<(), AppError> {
    let jetstream = get_jetstream(nats_url).await?;
    const MAX_DELAY: u64 = 30;
    let mut attempt: u16 = 0;
    let mut con_delay: u64 = 1;

    loop {
        let started = tokio::time::Instant::now();
        let reason: String = match consume(&jetstream, &state).await {
            Ok(()) => "NATS consumer stream ended".to_string(),
            Err(AppError::EngineError(e)) => {
                error!(error = %e, "Stockfish is dead");
                return Err(AppError::EngineError(e));
            }
            Err(e) => e.to_string(),
        };
        if started.elapsed() > Duration::from_secs(30) {
            attempt = 0;
            con_delay = 1;
        }
        attempt = attempt.saturating_add(1);
        warn!(
            reason = %reason,
            attempt,
            retry_in_secs = con_delay,
            "Failed to connect to consumer; retrying"
        );
        tokio::time::sleep(Duration::from_secs(con_delay)).await;
        con_delay = (con_delay * 2).min(MAX_DELAY);
    }
}

async fn publish_message(
    msg: &NatsBotResponseEvent,
    jetstream: &Context,
    subject: &str,
) -> Result<(), AppError> {
    let game_id = msg.game_id();
    let version = msg.version();
    let payload = Bytes::from(serde_json::to_vec(msg)?);
    let ack_future = jetstream
        .publish(subject.to_string(), payload)
        .await
        .map_err(|e| {
            AppError::NatsError(format!(
                "Failed to publish response (gameId={game_id}, version={version}, subject={subject}): {e}"
            ))
        })?;
    debug!(
        game_id = %game_id,
        version,
        subject = %subject,
        "Published bot response to JetStream"
    );
    ack_future.await.map_err(|e| {
        AppError::NatsError(format!(
            "JetStream did not acknowledge response (gameId={game_id}, version={version}, subject={subject}): {e}"
        ))
    })?;
    debug!(
        game_id = %game_id,
        version,
        subject = %subject,
        "JetStream acknowledged bot response"
    );

    Ok(())
}

async fn consume(jetstream: &Context, state: &AppState) -> Result<(), AppError> {
    let consumer: PullConsumer = jetstream
        .get_consumer_from_stream("engine_worker", "CHESS")
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get consumer: {e}")))?;
    info!("Listening NATS on stream CHESS, consumer engine_worker");
    let mut messages = consumer
        .messages()
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get messages from consumer: {e}")))?;
    while let Some(item) = messages.next().await {
        let msg = match item {
            Ok(msg) => msg,
            Err(e) => {
                warn!(error = %e, "Failed to get message from consumer");
                continue;
            }
        };
        let subject = msg.subject.as_str().to_string();
        debug!(
            subject = %subject,
            payload = %String::from_utf8_lossy(&msg.payload),
            "Received NATS message"
        );

        let request = match serde_json::from_slice::<NatsBotRequestEvent>(&msg.payload) {
            Ok(request) => request,
            Err(e) => {
                error!(
                    subject = %subject,
                    error = %e,
                    "Invalid bot request payload; terminating message"
                );
                ack(&msg, AckKind::Term).await;
                continue;
            }
        };
        let game_id = request.game_id.as_str().to_string();
        let version = request.version;
        let response_subject = format!("chess.engine.response.{game_id}");

        let response = match nats_bot_move(Arc::clone(state), request).await {
            Ok(response) => response,
            Err(AppError::EngineError(e)) => {
                error!(
                    subject = %subject,
                    game_id = %game_id,
                    version,
                    error = %e,
                    "Engine error while processing bot request; aborting consumer"
                );
                ack(&msg, AckKind::Nak(None)).await;
                return Err(AppError::EngineError(e));
            }
            Err(e) => {
                error!(
                    subject = %subject,
                    game_id = %game_id,
                    version,
                    error = %e,
                    "Failed to process bot request; terminating message"
                );
                ack(&msg, AckKind::Term).await;
                continue;
            }
        };

        match publish_message(&response, jetstream, &response_subject).await {
            Ok(()) => ack(&msg, AckKind::Ack).await,
            Err(e) => {
                let delivered = msg.info().map(|i| i.delivered).unwrap_or(1);
                if delivered >= 3 {
                    error!(
                        subject = %subject,
                        game_id = %game_id,
                        version,
                        delivered,
                        error = %e,
                        "Failed to publish bot response after retries; terminating message"
                    );
                    ack(&msg, AckKind::Term).await;
                } else {
                    warn!(
                        subject = %subject,
                        game_id = %game_id,
                        version,
                        delivered,
                        error = %e,
                        "Failed to publish bot response; scheduling retry"
                    );
                    ack(&msg, AckKind::Nak(Some(Duration::from_secs(5)))).await;
                }
            }
        }
    }
    Ok(())
}

async fn ack(msg: &jetstream::Message, kind: AckKind) {
    let subject = msg.subject.as_str();
    match msg.ack_with(kind).await {
        Ok(()) => debug!(subject = %subject, kind = ?kind, "Acknowledged NATS message"),
        Err(e) => warn!(
            subject = %subject,
            kind = ?kind,
            error = %e,
            "Failed to acknowledge NATS message"
        ),
    }
}
