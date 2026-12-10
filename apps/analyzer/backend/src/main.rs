use axum::{
    Router,
    routing::{get, post},
};
mod service;
mod errors;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/analyzegame", get(|| async {"analyzed game"}));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3010").await.unwrap();
    tracing::info!("HTTP server running on 0.0.0.0:3010");
    axum::serve(listener, app).await.unwrap();
}
