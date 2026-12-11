mod errors;
mod service;
use anyhow::Context;
use axum::{
    Router,
    routing::{get, post},
};
use std::{env, path::Path};

use async_nats::ConnectOptions;
use contracts::errors::AppError;
use service::http::handlers::handle_analyze;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    let env_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenvy::from_path(env_path).context("File .env is not found in crate folder")?;
    let nats_url = env::var("NATS_URL").context("Env variable `NATS_URL` not set")?;
    let options = ConnectOptions::new()
        .retry_on_initial_connect()
        .max_reconnects(Some(3));
    let client = options.connect(nats_url.clone()).await.map_err(|e| {
        AppError::NatsError(format!(
            "Failed to connect to NATS with url {nats_url}. Error: {e}"
        ))
    })?;
    tracing::info!("{}", client.connection_state());
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/analyzegame", post(handle_analyze));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3010").await.unwrap();
    tracing::info!("HTTP server running on 0.0.0.0:3010");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
