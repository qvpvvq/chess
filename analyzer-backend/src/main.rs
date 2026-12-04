use axum::{
    Router,
    routing::{get, post},
};
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
}
