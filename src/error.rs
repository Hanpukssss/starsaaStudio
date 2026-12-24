use std::collections::BTreeMap;

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

pub type Result<T> = std::result::Result<T, ApiError>;

pub enum ApiError {
    Message(StatusCode, &'static str),
    Validation(BTreeMap<String, Vec<String>>),
    Internal,
}

impl ApiError {
    pub fn invalid(field: &str, message: &str) -> Self {
        Self::Validation(BTreeMap::from([(field.into(), vec![message.into()])]))
    }

    pub fn unauthorized() -> Self {
        Self::Message(StatusCode::UNAUTHORIZED, "Unauthenticated.")
    }

    pub fn not_found() -> Self {
        Self::Message(StatusCode::NOT_FOUND, "Not found")
    }

    pub fn no_slots() -> Self {
        Self::Message(
            StatusCode::UNPROCESSABLE_ENTITY,
            "No available slots for this session",
        )
    }

    pub fn internal(error: impl std::fmt::Display) -> Self {
        eprintln!("{error}");
        Self::Internal
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::internal(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Message(status, message) => (status, Json(json!({ "message": message }))),
            Self::Validation(errors) => {
                let message = errors
                    .values()
                    .flatten()
                    .next()
                    .cloned()
                    .unwrap_or_default();
                (
                    StatusCode::UNPROCESSABLE_ENTITY,
                    Json(json!({ "message": message, "errors": errors })),
                )
            }
            Self::Internal => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "message": "Internal server error" })),
            ),
        }
        .into_response()
    }
}
