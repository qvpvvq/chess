use crate::service::http::dto::HttpPgnRequest;
use crate::{errors::ApiError, service::nats::get_inbox_and_subscriber};
use async_nats::Client;
use async_stream::stream;
use axum::{
    Json,
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use bytes::Bytes;
use chess_core::AppError;
use chess_core::parser::parse_pgn;
use contracts::{ANALYSIS_REQUEST_SUBJECT, NatsAnalysisResponse};
use futures_util::{Stream, StreamExt};

pub async fn handle_analyze(
    State(nats): State<Client>,
    Json(payload): Json<HttpPgnRequest>,
) -> Result<Sse<impl Stream<Item = Result<Event, ApiError>>>, ApiError> {
    let parsed_game = parse_pgn(&payload.pgn)?;
    let subscription = get_inbox_and_subscriber(&nats).await?;
    tracing::debug!(
        inbox = %subscription.inbox,
        payload = ?parsed_game,
        "Analysis request received"
    );
    let game_bytes: Bytes = serde_json::to_vec(&parsed_game)
        .map_err(AppError::from)?
        .into();
    nats.publish_with_reply(ANALYSIS_REQUEST_SUBJECT, subscription.inbox, game_bytes)
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to publish message {e}")))?;
    let mut subscriber = subscription.subscriber;
    let stream = stream! {
      while let Some(msg) = subscriber.next().await {
         let response: NatsAnalysisResponse = match serde_json::from_slice(&*msg.payload){
           Ok(s) => s,
           Err(e) => {
             yield Err(AppError::SerializationError(format!("Failed to serialize response: {e}")).into());
             return
           }
        };
         let is_final = matches!(
             response,
             NatsAnalysisResponse::Final { .. } | NatsAnalysisResponse::Error { .. }
         );
         let event = match Event::default().json_data(response) {
           Ok(r) => r,
           Err(e) => {
             yield Err(AppError::SerializationError(format!("Failed to serialize SSE event: {e}")).into());
             return
           }
         };
         yield Ok(event);
         if is_final {return}
      }
    };
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
