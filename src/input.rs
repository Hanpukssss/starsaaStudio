use axum::{
    body::to_bytes,
    extract::{FromRequest, Multipart, Request},
    http::{StatusCode, header},
};
use serde_json::{Map, Value};

use crate::error::{ApiError, Result};

const REQUEST_LIMIT: usize = 3 * 1024 * 1024;

#[derive(Default)]
pub struct Input {
    fields: Map<String, Value>,
    pub image: Option<Vec<u8>>,
}

impl FromRequest<crate::AppState> for Input {
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &crate::AppState) -> Result<Self> {
        let content_type = request
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(';').next())
            .unwrap_or_default()
            .to_owned();

        let mut input = Self::default();
        if content_type == "multipart/form-data" {
            let mut multipart = Multipart::from_request(request, state)
                .await
                .map_err(|_| ApiError::invalid("request", "Invalid multipart form."))?;
            while let Some(field) = multipart.next_field().await.map_err(|error| {
                ApiError::Message(error.status(), "Unable to read multipart form.")
            })? {
                let name = field.name().unwrap_or_default().to_owned();
                let is_file = field.file_name().is_some();
                if name == "image" && is_file {
                    let bytes = field.bytes().await.map_err(|error| {
                        ApiError::Message(error.status(), "Unable to read uploaded image.")
                    })?;
                    if !bytes.is_empty() {
                        input.image = Some(bytes.to_vec());
                    }
                } else if !is_file {
                    let value = field.text().await.map_err(|error| {
                        ApiError::Message(error.status(), "Unable to read multipart form.")
                    })?;
                    input.fields.insert(name, Value::String(value));
                }
            }
        } else {
            let bytes = to_bytes(request.into_body(), REQUEST_LIMIT)
                .await
                .map_err(|_| {
                    ApiError::Message(StatusCode::PAYLOAD_TOO_LARGE, "Request too large.")
                })?;
            if bytes.is_empty() {
                return Ok(input);
            }
            input.fields = match content_type.as_str() {
                "application/json" => serde_json::from_slice(&bytes)
                    .map_err(|_| ApiError::invalid("request", "Invalid JSON object."))?,
                "application/x-www-form-urlencoded" => {
                    let fields: Vec<(String, String)> = serde_urlencoded::from_bytes(&bytes)
                        .map_err(|_| ApiError::invalid("request", "Invalid form."))?;
                    fields
                        .into_iter()
                        .map(|(key, value)| (key, Value::String(value)))
                        .collect()
                }
                _ => {
                    return Err(ApiError::Message(
                        StatusCode::UNSUPPORTED_MEDIA_TYPE,
                        "Unsupported content type.",
                    ));
                }
            };
        }
        Ok(input)
    }
}

impl Input {
    pub fn string(&self, field: &str) -> Result<Option<&str>> {
        let Some(value) = self.fields.get(field).filter(|value| !value.is_null()) else {
            return Ok(None);
        };
        let mut value = value
            .as_str()
            .ok_or_else(|| ApiError::invalid(field, "This field must be a string."))?;
        if !matches!(field, "password" | "password_confirmation") {
            value = value.trim();
        }
        Ok(Some(value).filter(|value| !value.is_empty()))
    }

    pub fn required(&self, field: &str) -> Result<&str> {
        self.string(field)?
            .ok_or_else(|| ApiError::invalid(field, "This field is required."))
    }

    pub fn number<T: std::str::FromStr>(&self, field: &str) -> Result<T> {
        let parse = |value: &str| value.trim().parse().ok();
        self.fields
            .get(field)
            .and_then(|value| match value {
                Value::String(value) => parse(value),
                Value::Number(value) => parse(&value.to_string()),
                _ => None,
            })
            .ok_or_else(|| ApiError::invalid(field, "This field must be a valid number."))
    }

    pub fn boolean(&self, field: &str, default: bool) -> Result<bool> {
        match self.fields.get(field) {
            None => Ok(default),
            Some(Value::Bool(value)) => Ok(*value),
            Some(Value::Number(value)) if value.as_u64() == Some(1) => Ok(true),
            Some(Value::Number(value)) if value.as_u64() == Some(0) => Ok(false),
            Some(Value::String(value)) if value.trim() == "1" => Ok(true),
            Some(Value::String(value)) if value.trim() == "0" => Ok(false),
            _ => Err(ApiError::invalid(
                field,
                "This field must be true or false.",
            )),
        }
    }

    pub fn has_value(&self, field: &str) -> bool {
        self.fields.get(field).is_some_and(|value| {
            !value.is_null() && !value.as_str().is_some_and(|value| value.trim().is_empty())
        })
    }
}
