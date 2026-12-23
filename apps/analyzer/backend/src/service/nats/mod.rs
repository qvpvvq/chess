mod models;
use async_nats::{Client, ConnectOptions};
use chess_core::AppError;
use models::InboxSubscription;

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
