use crate::errors::ApiError;
use axum::Json;
use chess_core::parser::parse_pgn;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Deserialize, Debug)]
pub struct AnalyzeRequest {
    pub pgn: String,
}
#[derive(Serialize, Debug)]
pub struct AnalyzePrimaryResponse {
    pub response: String,
    pub analysis_id: String,
}
pub async fn handle_analyze(
    Json(payload): Json<AnalyzeRequest>,
) -> Result<Json<AnalyzePrimaryResponse>, ApiError> {
    let (meta, moves) = parse_pgn(&payload.pgn)?;

    let analysis_id = Uuid::new_v4().to_string();
    tracing::info!(
        "metadata: {:#?} | moves len: {} | id: {}",
        meta,
        moves.len(),
        analysis_id
    );
    Ok(Json(AnalyzePrimaryResponse {
        response: "Партия принята на анализ".to_string(),
        analysis_id,
    }))
}
