use contracts::errors::AppError;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
pub struct ApiError(pub AppError);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_msg) = match self.0 {
            AppError::BadPgn(msg) | AppError::BadFen(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::EngineError(msg) | AppError::SerializationError(msg) | AppError::NatsError(msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
            AppError::InvalidNatsRequest(_) => {
                tracing::error!("InvalidNatsRequest дошёл до HTTP-слоя (баг)");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal error".to_string(),
                )
            }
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