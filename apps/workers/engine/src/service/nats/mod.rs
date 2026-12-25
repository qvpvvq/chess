mod analysis_mode;
mod bot_mode;
mod events;
mod nats_handlers;
pub use self::analysis_mode::listen_analysis_subject;
pub use self::bot_mode::run_nats;
use async_nats::jetstream::{self, Context};
use async_nats::{Client, ConnectOptions};
use chess_core::AppError;
pub async fn get_nats_client(nats_url: String) -> Result<Client, AppError> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(nats_url)
        .await
        .map_err(|e| AppError::NatsError(format!("failed to connect nats: {e}")))?;
    Ok(client)
}

pub async fn get_jetstream(nats_url: String) -> Result<Context, AppError> {
    let nats = get_nats_client(nats_url).await?;
    Ok(jetstream::new(nats))
}
