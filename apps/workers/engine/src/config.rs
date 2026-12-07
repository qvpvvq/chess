use std::{env, path::PathBuf};

#[derive(Debug, Clone)]
pub struct Config {
    pub stockfish_path: PathBuf,
    pub nats_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();
        let stockfish_path = Self::resolve_stockfish_env();
        let nats_url = Self::get_var("NATS_URL").unwrap_or_else(|e| {
            tracing::warn!("Nats URL set as default. error: {e}");
            "nats://localhost:4222".to_string()
        });

        Self {
            stockfish_path,
            nats_url,
        }
    }

    fn get_var(name: &str) -> Result<String, String> {
        env::var(name).map_err(|_| format!("Environment variable {name} not set"))
    }
    fn resolve_stockfish_env() -> PathBuf {
        if let Ok(path) = Self::get_var("STOCKFISH_PATH") {
            let path = PathBuf::from(path);
            tracing::info!(
                "STOCKFISH_PATH environment variable is set: {}",
                path.display()
            );
            return path;
        }
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        path.push("bin");
        path.push("stockfish");
        path.set_extension(env::consts::EXE_EXTENSION);
        if path.exists() {
            tracing::info!(
                "Environment variable STOCKFISH_PATH not set, set path as: {}",
                path.display()
            );
            path
        } else {
            tracing::warn!(
                "Environment variable STOCKFISH_PATH not set, set path to PATH as: stockfish"
            );
            PathBuf::from("stockfish")
        }
    }
}
