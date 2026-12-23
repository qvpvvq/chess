use serde::{Deserialize, Serialize};
use shakmaty::Chess;

use crate::AppError;
#[derive(Default, Debug, Deserialize, Serialize)]
pub struct GameMetadata {
    pub white: Option<String>,
    pub black: Option<String>,
    pub result: Option<String>,
    pub event: Option<String>,
}

pub struct MovesStorage {
    pub meta: GameMetadata,
    pub moves: Vec<ParsedMove>,
    pub pos: Chess,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ParsedGame {
    pub meta: GameMetadata,
    pub moves: Vec<ParsedMove>,
}

impl TryFrom<&[u8]> for ParsedGame {
    type Error = AppError;

    fn try_from(bytes: &[u8]) -> Result<Self, Self::Error> {
        serde_json::from_slice(&bytes).map_err(|e| AppError::SerializationError(e.to_string()))
    }
}

impl TryFrom<ParsedGame> for Vec<u8> {
    type Error = AppError;

    fn try_from(game: ParsedGame) -> Result<Self, Self::Error> {
        serde_json::to_vec(&game).map_err(|e| AppError::SerializationError(e.to_string()))
    }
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
