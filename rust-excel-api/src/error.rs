use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// API error type that maps to HTTP responses.
pub enum ApiError {
    NotFound(String),
    BadRequest(String),
    Internal(String),
    Conflict(String),
}

impl From<rust_excel_core::ExcelError> for ApiError {
    fn from(err: rust_excel_core::ExcelError) -> Self {
        match &err {
            rust_excel_core::ExcelError::SheetNotFound(_) => ApiError::NotFound(err.to_string()),
            rust_excel_core::ExcelError::SheetAlreadyExists(_) => {
                ApiError::Conflict(err.to_string())
            }
            rust_excel_core::ExcelError::InvalidCell(_, _) => ApiError::BadRequest(err.to_string()),
            _ => ApiError::Internal(err.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, msg),
        };

        let body = json!({ "error": message });
        (status, axum::Json(body)).into_response()
    }
}
