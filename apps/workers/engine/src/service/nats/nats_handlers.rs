use crate::core::{Analyzer, bot::bot_move, models::AppState};
use chess_core::{AppError, ParsedMove};
use contracts::{NatsBotRequestEvent, NatsBotResponseEvent, UciMove};

pub async fn nats_bot_move(
    state: AppState,
    request: NatsBotRequestEvent,
) -> Result<NatsBotResponseEvent, AppError> {
    let bot_result = match bot_move(state, request.fen.to_string()).await {
        Ok((chessmove, eval)) => {
            let uci = UciMove::try_from(chessmove)
                .expect("stockfish returned invalid uci move — this should be impossible");
            NatsBotResponseEvent::Ok {
                game_id: request.game_id,
                version: request.version,
                uci,
                eval: eval.into(),
            }
        }
        Err(AppError::EngineError(e)) => {
            return Err(AppError::EngineError(format!("stockfish error: {e}")));
        }
        Err(AppError::BadFen(e)) => NatsBotResponseEvent::Error {
            game_id: request.game_id,
            version: request.version,
            error: e.to_string(),
        },
        Err(other) => return Err(other),
    };
    Ok(bot_result)
}
