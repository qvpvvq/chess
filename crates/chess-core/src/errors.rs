use thiserror::Error;
#[derive(Debug, Error)]
pub enum AppError {
    #[error("invalid PGN: {0}")]
    BadPgn(String), // Невалидный PGN (Вина клиента)

    #[error("invalid FEN: {0}")]
    BadFen(String), // Невалидный FEN (вина клиента)

    #[error("engine error: {0}")]
    EngineError(String), // Ошибка Стокфиша (вина сервера)

    #[error("invalid NATS request: {0}")]
    InvalidNatsRequest(String), // Неподдерживаемая тема: повтор не поможет

    #[error("serialization error: {0}")]
    SerializationError(String), // Битый JSON,

    #[error("NATS error: {0}")]
    NatsError(String),
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::SerializationError(err.to_string())
    }
}
