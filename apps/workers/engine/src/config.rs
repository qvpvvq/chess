use anyhow::Context;
use std::{env, path::PathBuf};
#[derive(Debug, Clone)]
pub enum Mode {
    Analysis,
    Bot,
}
#[derive(Debug, Clone)]
pub struct Config {
    pub stockfish_path: PathBuf,
    pub nats_url: String,
    pub worker_mode: Mode,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let _ = dotenvy::dotenv();
        let stockfish_path = Self::resolve_stockfish_env();
        let nats_url = Self::get_var("NATS_URL").unwrap_or_else(|e| {
            tracing::warn!("Nats URL set as default. error: {e}");
            "nats://localhost:4222".to_string()
        });
        let worker_mode: Mode = Self::resolve_worker_mode()?;
        Ok(Self {
            stockfish_path,
            nats_url,
            worker_mode,
        })
    }

    fn get_var(name: &str) -> anyhow::Result<String> {
        let var = env::var(name).context(format!("Environment variable {name} not set"))?;
        Ok(var)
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

    fn resolve_worker_mode() -> anyhow::Result<Mode> {
        let env_mode = Self::get_var("WORKER_MODE")?;
        match env_mode.to_ascii_lowercase().as_str() {
            "analysis" => Ok(Mode::Analysis),
            "bot" => Ok(Mode::Bot),
            other => Err(anyhow::anyhow!(
                "unknown WORKER_MODE (correct is \"ANALYSIS\" / \"BOT\"): {other}"
            )),
        }
    }
}
