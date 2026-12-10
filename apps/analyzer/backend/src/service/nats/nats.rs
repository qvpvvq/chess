use async_nats::ConnectOptions;
use async_nats::jetstream;
use async_nats::jetstream::consumer::PullConsumer;
use async_nats::jetstream::{AckKind, Context};

pub async fn run_nats(nats_url: String) -> Result<(), AppError> {
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(nats_url) // УБРАТь. ПЕРЕНЕСТИ В Main и передать сюда!!!
        .await
        .map_err(|e| chess_errors::(format!("failed to connect nats: {e}")))?;
    let jetstream: Context = jetstream::new(client);
}