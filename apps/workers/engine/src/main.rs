mod config;
mod core;
mod service;
use crate::service::nats::{listen_analysis_subject, run_nats};
use anyhow::Context;
use axum::{Router, routing::get};
use config::{Config, Mode};
use core::Analyzer;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Configs / settings
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("warn,chess_analyzer=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let config = Config::from_env()?;

    // State (Stockfish) init
    let stockfish_path_str = config
        .stockfish_path
        .to_str()
        .context("Path to stockfish contains non-UTF8 literals")?;

    let analyzer = Analyzer::new(stockfish_path_str)
        .with_context(|| format!("Failed to run Stockfish with path: {stockfish_path_str}"))?;
    let state: Arc<Mutex<Analyzer>> = Arc::new(Mutex::new(analyzer));
    tracing::info!("state initialized");

    // NATS worker init
    let nats_state = Arc::clone(&state);

    let nats_url = config.nats_url.clone();

    let nats_handle = match config.worker_mode {
        Mode::Bot => {
            let state = Arc::clone(&state);
            tokio::spawn(async move {
                if let Err(e) = run_nats(state, nats_url).await {
                    tracing::error!("run_nats failed: {e}");
                }
            })
        }
        Mode::Analysis => {
            let nats_arc = crate::service::nats::get_nats_client(nats_url)
                .await
                .unwrap();
            let state = Arc::clone(&state);
            tokio::spawn(async move {
                if let Err(e) = listen_analysis_subject(&nats_arc, state).await {
                    tracing::error!("listen_analysis_subject failed: {e}");
                }
            })
        }
    };
    //HTTP init
    let app = Router::new().route("/health", get(|| async { "OK" }));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .context("Failed to bind port 3000")?;
    tracing::info!("HTTP server running on 0.0.0.0:3000");
    let http_server = axum::serve(listener, app);
    tokio::select! {
        res = nats_handle => {
            match res {
                Ok(_) => tracing::error!("NATS task terminated unexpectedly"),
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
