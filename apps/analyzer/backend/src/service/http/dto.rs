use contracts::MoveAnalysis;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct HttpPgnRequest {
    pub pgn: String,
}
pub type SseAnalysisResponse = MoveAnalysis;
