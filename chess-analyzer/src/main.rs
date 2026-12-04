mod core;
mod errors;
mod service;

use axum::{
    Router,
    routing::{get, post},
};
use core::Analyzer;
use service::http::{handle_analyze_full_game, handle_bot_move};
use std::env;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::service::nats::run_nats;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let engine_base_name = env::var("STOCKFISH_NAME").expect("Ошибка связанная с env");
    let engine_filename = format!("{}{}", engine_base_name, env::consts::EXE_SUFFIX);
    let engine_path = Arc::new(format!("./bin/{}", engine_filename));
    let analyzer = Analyzer::new(&engine_path).expect("Не удалось запустить Stockfish");
    let state: Arc<Mutex<Analyzer>> = Arc::new(Mutex::new(analyzer));
    tracing::info!("state initialized");
    let nats_state = Arc::clone(&state);
    let nats_handle = tokio::spawn(async move {
        run_nats(nats_state).await
    });
    let app = Router::new()
        .route("/analyze_game", post(handle_analyze_full_game))
        .route("/fen", post(handle_bot_move))
        .route("/health", get(|| async { "OK" }))
        .with_state(Arc::clone(&state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("HTTP server running on 0.0.0.0:3000");
    let http_server = axum::serve(listener, app);
    tokio::select! {
        res = nats_handle => {
            match res {
                Ok(Ok(())) => tracing::error!("NATS task terminated unexpectedly"),
                Ok(Err(e)) => tracing::error!("NATS task failed: {e}"),
                Err(join) => tracing::error!("NATS task panicked/was canceled: {join}"),
            }
            return
        }
        res = http_server => {
            tracing::error!("HTTP server terminated {res:?}");
            return
        }
    }
}
