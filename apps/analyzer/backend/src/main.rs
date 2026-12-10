use std::env;
use anyhow::Context;
use axum::{
    Router,
    routing::{get, post},
};

use async_nats::ConnectOptions;
use errors::ApiError;
use contracts::errors::AppError;
mod service;
mod errors;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    dotenvy::dotenv().ok();
    let env_path = format!("{}",env!("CARGO_MANIFEST_DIR"))
    dotenvy::from_path().ok();
    tracing_subscriber::fmt::init();
    let nats_url = env::var("NATS_URL").context("Env variable `NATS_URL` not set")?;
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(None);
    let client = options
        .connect(nats_url.clone())
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to connect to NATS with url {nats_url}. Error: {e}")))?;

    println!("{:?}", client);
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/analyzegame", get(|| async {"analyzed game"}));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3010").await.unwrap();
    tracing::info!("HTTP server running on 0.0.0.0:3010");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
