use crate::core::models::Eval;
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatsBotRequestEvent {
    #[serde(rename = "gameId")]
    pub game_id: String,
    pub version: u64,
    pub fen: String, // снапшот всей доски
    pub color: Color,
    pub history: Vec<String>, // история ходов в UCI формате
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Black,
    White,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NatsBotResponseEvent {
    #[serde(rename_all = "camelCase")]
    Ok {
        game_id: String,
        version: u64,
        uci: String,
        eval: Eval,
    },
    #[serde(rename_all = "camelCase")]
    Error {
        game_id: String,
        version: u64,
        error: String,
    },
}
impl NatsBotResponseEvent {
    pub fn game_id(&self) -> String {
        match self {
            NatsBotResponseEvent::Ok { game_id, .. } => game_id.clone(),
            NatsBotResponseEvent::Error { game_id, .. } => game_id.clone(),
        }
    }
    pub fn version(&self) -> u64 {
        match self {
            NatsBotResponseEvent::Ok { version, .. } => *version,
            NatsBotResponseEvent::Error { version, .. } => *version,
        }
    }
}
