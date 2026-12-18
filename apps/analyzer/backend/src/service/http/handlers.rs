use crate::service::http::dto::{HttpPgnRequest, SseAnalysisResponse};
use crate::service::nats::AnalysisRequest;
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
use futures_util::{Stream, StreamExt};

pub async fn handle_analyze(
    State(nats): State<Client>,
    Json(payload): Json<HttpPgnRequest>,
) -> Result<Sse<impl Stream<Item = Result<Event, ApiError>>>, ApiError> {
    let parsed_game: AnalysisRequest = parse_pgn(&payload.pgn)?.into();
    let subscription = get_inbox_and_subscriber(&nats).await?;
    let game_bytes: Bytes = serde_json::to_vec(&parsed_game)
        .map_err(AppError::from)?
        .into();
    nats.publish_with_reply("analysis.request", subscription.inbox, game_bytes)
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to publish message {e}")))?;
    let mut subscriber = subscription.subscriber;
    let stream = stream! {
      while let Some(msg) = subscriber.next().await {
         let response: SseAnalysisResponse = match serde_json::from_slice(&*msg.payload){
           Ok(r) => r,
           Err(e) => {
             yield Err(AppError::SerializationError(format!("Failed to serialize response: {e}")).into());
             return
           }
        };

         let event = match Event::default().json_data(response) {
           Ok(r) => r,
           Err(e) => {
             yield Err(AppError::SerializationError(format!("Failed to serialize SSE event: {e}")).into());
             return
           }
         };
         yield Ok(event);
      }
    };
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
