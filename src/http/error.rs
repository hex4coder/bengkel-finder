use axum::{Json, http::StatusCode, response::IntoResponse};
use serde_json::json;

use crate::domain::repository::RepositoryError;

pub enum AppError {
    NotFound,
    BadRequest(String),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, msg) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "data tidak ditemukan".to_string()),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Internal(m) => (StatusCode::INTERNAL_SERVER_ERROR
            , m),
        };
        (status, Json(json!({"error": msg}))).into_response()
    }
}


// error validasi
impl From<String> for AppError {
    fn from(value: String) -> Self {
        AppError::BadRequest(value)
    }
}

impl From<RepositoryError> for AppError {
    fn from(e: RepositoryError) -> Self {
        AppError::Internal(format!("{e:?}"))
    }
}