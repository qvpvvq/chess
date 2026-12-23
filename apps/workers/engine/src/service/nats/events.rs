use crate::core::models::Eval as CoreEval;
use contracts::Eval as ContractEval;
use contracts::{NatsAnalysisResponse, NatsBotResponseEvent};
impl From<CoreEval> for ContractEval {
    fn from(c: CoreEval) -> Self {
        match c {
            CoreEval::Cp(value) => ContractEval::Cp(value),
            CoreEval::Mate(value) => ContractEval::Mate(value),
        }
    }
}

pub trait NatsBotResponseExt {
    fn game_id(&self) -> &str;
    fn version(&self) -> i64;
}

impl NatsBotResponseExt for NatsBotResponseEvent {
    fn game_id(&self) -> &str {
        match self {
            NatsBotResponseEvent::Ok { game_id, .. } => game_id,
            NatsBotResponseEvent::Error { game_id, .. } => game_id,
        }
    }

    fn version(&self) -> i64 {
        match self {
            NatsBotResponseEvent::Ok { version, .. } => *version,
            NatsBotResponseEvent::Error { version, .. } => *version,
        }
    }
}
