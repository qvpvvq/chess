use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chess_core::AppError;
use serde_json::json;
use std::fmt;
#[derive(Debug)]
pub struct ApiError(pub AppError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_msg) = match self.0 {
            AppError::BadPgn(msg) | AppError::BadFen(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::EngineError(_)
            | AppError::SerializationError(_)
            | AppError::NatsError(_)
            | AppError::InvalidNatsRequest(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal error".to_string(),
            ),
        };
        let body = Json(json!({"error": error_msg, "status": status.as_u16()}));
        (status, body).into_response()
    }
}
impl From<AppError> for ApiError {
    fn from(e: AppError) -> Self {
        ApiError(e)
    }
}
impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl std::error::Error for ApiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

impl From<async_nats::Error> for ApiError {
    fn from(err: async_nats::Error) -> Self {
        ApiError(AppError::NatsError(err.to_string()))
    }
}
