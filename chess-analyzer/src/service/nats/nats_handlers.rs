use crate::{
    core::{bot::bot_move, models::AppState},
    service::nats::events::{NatsBotRequestEvent, NatsBotResponseEvent},
};

pub async fn nats_bot_move(state: AppState, request: NatsBotRequestEvent) -> NatsBotResponseEvent {
    let bot_result = match bot_move(state, request.fen).await {
        Ok((chessmove, eval)) => NatsBotResponseEvent::Ok {
            game_id: request.game_id,
            version: request.version,
            uci: chessmove,
            eval,
        },
        Err(e) => NatsBotResponseEvent::Error {
            game_id: request.game_id,
            version: request.version,
            error: e.to_string(),
        },
    };
    bot_result
}
