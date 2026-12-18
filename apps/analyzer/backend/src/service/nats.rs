use async_nats::{Client, Subscriber};
use contracts::errors::AppError;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
struct InboxSubscription {
    pub subscriber: Subscriber,
    pub inbox: String,
}
pub async fn get_inbox_and_subscriber(nats: &Client) -> Result<InboxSubscription, AppError> {
    let inbox = nats.new_inbox();
    let subscriber = nats
        .subscribe(inbox.clone())
        .await
        .map_err(|e| AppError::NatsError(format!("Не удалось подписаться на inbox: {e}")))?;
    Ok(InboxSubscription { subscriber, inbox })
}
