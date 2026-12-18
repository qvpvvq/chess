use crate::{errors::ApiError, service::nats::get_inbox_and_subscriber};
use async_nats::Client;
use async_stream::stream;
use axum::{
    Json,
    extract::State,
    response::sse::{Event, KeepAlive, Sse},
};
use chess_core::parser::parse_pgn;
use contracts::errors::AppError;
use futures_util::{Stream, StreamExt, stream};
use serde::{Deserialize, Serialize};
use std::convert::Infallible;

use uuid::Uuid;
#[derive(Deserialize, Debug, Serialize)]
pub struct AnalysisRequest {
    pub pgn: String,
}
#[derive(Serialize, Debug, Deserialize)]
pub struct AnalysisResponse {
    pub response: String,
}

pub async fn handle_analyze(
    State(nats): State<Client>,
    Json(payload): Json<AnalysisRequest>,
) -> Result<Sse<impl Stream<Item = Result<Event, ApiError>>>, ApiError> {
    let (meta, moves) = parse_pgn(&payload.pgn)?;
    let subscription = get_inbox_and_subscriber(&nats).await?;
    let mut subscriber = subscription.subscriber;
    nats.publish_with_reply(
        "analysis.request",
        subscription.inbox,
        serde_json::to_vec(&payload).unwrap().into(),
    );
    let stream = stream! { while let Some(msg) = subscriber.next().await {
         let response: AnalysisResponse = serde_json::from_slice(&*msg.payload).unwrap();
         let event = Event::default().json_data(response).unwrap();
         yield Ok(event);
    }};
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
