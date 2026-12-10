use std::fmt;
use thiserror::Error;
#[derive(Debug, Error)]
pub enum AppError {
    BadPgn(String),             // Невалидный PGN (Вина клиента)
    BadFen(String),             // Невалидный FEN (вина клиента)
    EngineError(String),        // Ошибка Стокфиша (вина сервера)
    InvalidNatsRequest(String), // Неподдерживаемая тема: повтор не поможет
    SerializationError(String), // Битый JSON,
    NatsError(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::BadFen(msg)
            | AppError::BadPgn(msg)
            | AppError::EngineError(msg)
            | AppError::InvalidNatsRequest(msg)
            | AppError::SerializationError(msg)
            | AppError::NatsError(msg) => {
                write!(f, "{msg}")
            }
        }
    }
}
impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::SerializationError(err.to_string())
    }
}
