use async_nats::{Client, ConnectOptions, Subscriber};
use chess_core::{
    AppError,
    parser::{GameMetadata, ParsedGame},
};
use contracts::ParsedMove;
use serde::{Deserialize, Serialize};
pub struct InboxSubscription {
    pub subscriber: Subscriber,
    pub inbox: String,
}
#[derive(Deserialize, Debug, Serialize)]
pub struct AnalysisRequest {
    pub metadata: GameMetadata,
    pub moves: Vec<ParsedMove>,
}

impl From<ParsedGame> for AnalysisRequest {
    fn from(game: ParsedGame) -> Self {
        AnalysisRequest {
            metadata: game.meta,
            moves: game.moves,
        }
    }
}

pub async fn get_nats_client(url: String) -> Result<Client, AppError> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(10);
    let client = async_nats::connect_with_options(url, options)
        .await
        .map_err(|e| AppError::NatsError(format!("Failed connect to NATS {e}")))?;
    Ok(client)
}
pub async fn get_inbox_and_subscriber(nats: &Client) -> Result<InboxSubscription, AppError> {
    let inbox = nats.new_inbox();
    let subscriber = nats
        .subscribe(inbox.clone())
        .await
        .map_err(|e| AppError::NatsError(format!("Не удалось подписаться на inbox: {e}")))?;
    Ok(InboxSubscription { subscriber, inbox })
}
