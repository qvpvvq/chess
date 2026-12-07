mod config;
mod core;
mod errors;
mod service;
use crate::service::nats::run_nats;
use anyhow::Context;
use axum::{
    Router,
    routing::{get, post},
};
use config::Config;
use core::Analyzer;
use service::http::{handle_analyze_full_game, handle_bot_move};
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,chess_analyzer=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let config = Config::from_env();
    let stockfish_path_str = config
        .stockfish_path
        .to_str()
        .context("Path to stockfish contains non-UTF8 literals")?;

    let analyzer = Analyzer::new(stockfish_path_str)
        .with_context(|| format!("Failed to run Stockfish with path: {stockfish_path_str}"))?;
    let state: Arc<Mutex<Analyzer>> = Arc::new(Mutex::new(analyzer));
    tracing::info!("state initialized");
    let nats_state = Arc::clone(&state);
    let nats_handle = tokio::spawn(async move { run_nats(nats_state, config.nats_url).await });
    let app = Router::new()
        .route("/analyze_game", post(handle_analyze_full_game))
        .route("/fen", post(handle_bot_move))
        .route("/health", get(|| async { "OK" }))
        .with_state(Arc::clone(&state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .context("Failed to bind port 3000")?;
    tracing::info!("HTTP server running on 0.0.0.0:3000");
    let http_server = axum::serve(listener, app);
    tokio::select! {
        res = nats_handle => {
            match res {
                Ok(Ok(())) => tracing::error!("NATS task terminated unexpectedly"),
                Ok(Err(e)) => tracing::error!("NATS task failed: {e}"),
                Err(join) => tracing::error!("NATS task panicked/was canceled: {join}"),
            }
            anyhow::bail!("NATS task was stopped")
        }
        res = http_server => {
            tracing::error!("HTTP server terminated {res:?}");
            anyhow::bail!("HTTP server stopped")
        }
    }
}
