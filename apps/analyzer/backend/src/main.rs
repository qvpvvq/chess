mod errors;
mod service;
use anyhow::Context;
use axum::{
    Router,
    routing::{get, post},
};
use std::{env, path::Path};

use service::http::handlers::handle_analyze;
use tracing_subscriber::EnvFilter;

use crate::service::nats::get_nats_client;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,analyzer_backend=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let env_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenvy::from_path(env_path).context("File .env is not found in crate folder")?;
    let nats_url = env::var("NATS_URL").context("Env variable `NATS_URL` not set")?;
    let state = get_nats_client(nats_url).await?;
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/analyzegame", post(handle_analyze))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3010").await.unwrap();
    tracing::info!("HTTP server running on 0.0.0.0:3010");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
