use chess_core::{AppError, ParsedMove};
use serde::{Deserialize, Serialize};
use typify::import_types;
import_types!(
    schema = "../../contracts/dist/all.schema.json",
    derives = [schemars::JsonSchema],
);

#[derive(Serialize, Deserialize, Debug)]
pub struct MoveAnalysis {
    pub ply: usize,
    pub chessmove: ParsedMove,
    pub best_move: String,
    pub eval: Eval,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NatsAnalysisResponse {
    Progress { result: MoveAnalysis },
    Final { result: MoveAnalysis },
    Error { message: String },
}

impl TryFrom<&[u8]> for NatsAnalysisResponse {
    type Error = AppError;
    fn try_from(bytes: &[u8]) -> Result<Self, AppError> {
        serde_json::from_slice(&bytes).map_err(|e| AppError::SerializationError(e.to_string()))
    }
}

impl TryFrom<NatsAnalysisResponse> for Vec<u8> {
    type Error = AppError;
    fn try_from(response: NatsAnalysisResponse) -> Result<Self, AppError> {
        serde_json::to_vec(&response).map_err(|e| AppError::SerializationError(e.to_string()))
    }
}

pub const ANALYSIS_REQUEST_SUBJECT: &str = "analysis.request";
#[derive(Serialize, Deserialize, Debug)]
pub struct NatsAnalysisRequest {}
