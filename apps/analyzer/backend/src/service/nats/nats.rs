use async_nats::ConnectOptions;
use async_nats::jetstream;
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::Client;
use async_nats::jetstream::{AckKind, Context};
use contracts::errors::AppError;
use crate::errors::ApiError;
use async_nats::jetstream::{consumer::pull, stream};
use std::time::Duration;
use futures_util::StreamExt;
use tracing::{warn, info};

const MAX_DELIVER: i64 = 3;
const MAX_DELAY: u64 = 30;
pub async fn run_nats(nats_url: String) -> Result<(), ApiError> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(nats_url.clone())
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to connect to NATS with url {nats_url}. Error: {e}")))?;
    let jetstream: Context = jetstream::new(client);
    let stream = jetstream.get_stream("CHESS")
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to get stream CHESS: {e}")))?;
    let consumer = stream
        .get_or_create_consumer(
            "analysis-worker",
            pull::Config {
                durable_name: Some("analysis-worker".to_string()),
                filter_subject: "chess.engine.analysis.>".to_string(),
                ack_wait: Duration::from_secs(60),
                max_deliver: 3,
                ..Default::default()
            },
        )
        .await
        .map_err(|e|AppError::NatsError(format!("Failed to get stream consumer: {e}")))?;
    Ok(())
}
async fn consume(jetstream: &Context, client: &Client) -> Result<(), AppError> {
    let consumer = get_consumer(jetstream).await?;
    let mut messages = consumer
        .stream()
        .max_messages_per_batch(1)
        .messages()
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get messages: {e}")))?;

    while let Some(item) = messages.next().await {
        match item {
            Ok(msg) => handle_message(&msg, client).await,
            Err(e) => warn!("failed to get message: {e}"),
        }
    }
    Ok(())
}
async fn get_consumer(jetstream: &Context) -> Result<PullConsumer, AppError> {
    let stream = jetstream
        .get_stream("CHESS")
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get stream CHESS: {e}")))?;

    stream
        .get_or_create_consumer(
            "analysis-worker",
            pull::Config {
                durable_name: Some("analysis-worker".to_string()),
                filter_subject: "chess.engine.analysis.>".to_string(),
                ack_wait: Duration::from_secs(60),
                max_deliver: MAX_DELIVER,
                ..Default::default()
            },
        )
        .await
        .map_err(|e| AppError::NatsError(format!("failed to get consumer: {e}")))
}
async fn handle_message(msg: &jetstream::Message, client: &Client) {
    let Some(reply_to) = msg
        .headers
        .as_ref()
        .and_then(|h| h.get("Reply-To"))
        .map(|v| v.as_str().to_string())
    else {
        warn!("no Reply-To header, subject: {}", msg.subject);
        return ack(msg, AckKind::Term).await;
    };

    let (payload, kind) = match analyze(&msg.payload).await {
        Ok(result) => (result, AckKind::Ack),
        Err(e) => {
            error!("analysis failed: {e}");
            let delivered = msg.info().map(|i| i.delivered).unwrap_or(1);
            if matches!(e, AppError::EngineError(_)) && delivered < MAX_DELIVER {
                return ack(msg, AckKind::Nak(Some(Duration::from_secs(5)))).await;
            }
            let body = serde_json::json!({ "error": e.to_string() });
            (body.to_string().into_bytes(), AckKind::Term)
        }
    };

    if let Err(e) = client.publish(reply_to, payload.into()).await {
        warn!("failed to send reply: {e}");
    }
    ack(msg, kind).await;
}
async fn ack(msg: &jetstream::Message, kind: AckKind) {
    if let Err(e) = msg.ack_with(kind).await {
        warn!("Не удалось подтвердить сообщение ({kind:?}): {e}");
    }
}
