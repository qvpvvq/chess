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
pub struct ParsedMove {
    pub move_uci: String,
    pub move_san: String,
}

impl ParsedMove {
    pub fn new(move_uci: String, move_san: String) -> Self {
        Self { move_uci, move_san }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub enum NatsAnalysisResponse {
    Progress { result: MoveAnalysis },
    Final { result: MoveAnalysis },
    Error { message: String },
}

#[derive(Serialize, Deserialize, Debug)]
pub struct NatsAnalysisRequest {}
