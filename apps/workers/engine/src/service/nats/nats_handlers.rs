use crate::{
    core::{bot::bot_move, models::AppState},
    errors::AppError,
    service::nats::events::{NatsBotRequestEvent, NatsBotResponseEvent},
};

pub async fn nats_bot_move(
    state: AppState,
    request: NatsBotRequestEvent,
) -> Result<NatsBotResponseEvent, AppError> {
    let bot_result = match bot_move(state, request.fen).await {
        Ok((chessmove, eval)) => NatsBotResponseEvent::Ok {
            game_id: request.game_id,
            version: request.version,
            uci: chessmove,
            eval,
        },
        Err(AppError::EngineError(e)) => {
            return Err(AppError::EngineError(format!("stockfish error: {e}")));
        },
        Err(AppError::BadFen(e)) => NatsBotResponseEvent::Error {
            game_id: request.game_id,
            version: request.version,
            error: e.to_string(),
        },
        Err(other) => return Err(other),
    };
    Ok(bot_result)
}
