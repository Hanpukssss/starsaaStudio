use axum::{
    Json,
    extract::{FromRequestParts, State},
    http::{StatusCode, header, request::Parts},
};
use chrono::Utc;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    AppState,
    error::{ApiError, Result},
    input::Input,
    models::User,
};

const ISSUER: &str = "starsaastudio-rust";

pub struct TokenConfig {
    encoding: EncodingKey,
    decoding: DecodingKey,
    ttl_seconds: i64,
}

impl TokenConfig {
    pub fn new(secret: &[u8], ttl_seconds: i64) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
            ttl_seconds,
        }
    }
}

#[derive(Deserialize, Serialize)]
struct Claims {
    iss: String,
    sub: String,
    iat: i64,
    exp: i64,
    jti: String,
    role: String,
    uuid: String,
}

pub struct Auth {
    pub user: User,
    claims: Claims,
}

impl FromRequestParts<AppState> for Auth {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        let token = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|header| header.to_str().ok())
            .and_then(|header| header.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, token)| token.trim())
            .ok_or_else(ApiError::unauthorized)?;
        let mut validation = Validation::new(Algorithm::HS256);
        validation.leeway = 0;
        validation.set_issuer(&[ISSUER]);
        let claims = decode::<Claims>(token, &state.tokens.decoding, &validation)
            .map_err(|_| ApiError::unauthorized())?
            .claims;
        let user_id: u64 = claims.sub.parse().map_err(|_| ApiError::unauthorized())?;
        let user = sqlx::query_as::<_, User>(
            "SELECT users.* FROM users WHERE id = ? AND uuid = ?
             AND NOT EXISTS (SELECT 1 FROM revoked_tokens WHERE jti = ?)",
        )
        .bind(user_id)
        .bind(&claims.uuid)
        .bind(&claims.jti)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::unauthorized)?;
        Ok(Self { user, claims })
    }
}

pub struct Admin;

impl FromRequestParts<AppState> for Admin {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        if !Auth::from_request_parts(parts, state)
            .await?
            .user
            .is_admin()
        {
            return Err(ApiError::Message(StatusCode::FORBIDDEN, "Admin only"));
        }
        Ok(Self)
    }
}

fn token(config: &TokenConfig, user: &User) -> Result<String> {
    let now = Utc::now().timestamp();
    let claims = Claims {
        iss: ISSUER.to_owned(),
        sub: user.id.to_string(),
        iat: now,
        exp: now + config.ttl_seconds,
        jti: Uuid::new_v4().to_string(),
        role: user.role.clone(),
        uuid: user.uuid.clone(),
    };
    encode(&Header::new(Algorithm::HS256), &claims, &config.encoding).map_err(ApiError::internal)
}

fn email(input: &Input) -> Result<&str> {
    let email = input.required("email")?;
    if email.chars().count() > 255 || !email_address::EmailAddress::is_valid(email) {
        return Err(ApiError::invalid("email", "Enter a valid email address."));
    }
    Ok(email)
}

pub async fn password_hash(password: String, cost: u32) -> anyhow::Result<String> {
    Ok(tokio::task::spawn_blocking(move || bcrypt::hash(password, cost)).await??)
}

pub async fn register(
    State(state): State<AppState>,
    input: Input,
) -> Result<(StatusCode, Json<Value>)> {
    let name = input.required("name")?;
    if name.chars().count() > 255 {
        return Err(ApiError::invalid(
            "name",
            "The name must be at most 255 characters.",
        ));
    }
    let email = email(&input)?;
    let password = input.required("password")?;
    if password.chars().count() < 8 || password.len() > 72 || password.contains('\0') {
        return Err(ApiError::invalid(
            "password",
            "Use at least 8 characters and at most 72 bytes, without null characters.",
        ));
    }
    if input.string("password_confirmation")? != Some(password) {
        return Err(ApiError::invalid(
            "password",
            "The password confirmation does not match.",
        ));
    }
    let hash = password_hash(password.to_owned(), state.bcrypt_rounds)
        .await
        .map_err(ApiError::internal)?;
    let result = sqlx::query(
        "INSERT INTO users (uuid, name, email, password, role, created_at, updated_at)
         VALUES (?, ?, ?, ?, 'customer', UTC_TIMESTAMP(), UTC_TIMESTAMP())",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(name)
    .bind(email)
    .bind(hash)
    .execute(&state.db)
    .await;
    let id = match result {
        Ok(result) => result.last_insert_id(),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            return Err(ApiError::invalid(
                "email",
                "The email has already been taken.",
            ));
        }
        Err(error) => return Err(error.into()),
    };
    let user: User = sqlx::query_as("SELECT * FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await?;
    let token = token(&state.tokens, &user)?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "user": user, "token": token, "token_type": "bearer" })),
    ))
}

pub async fn login(State(state): State<AppState>, input: Input) -> Result<Json<Value>> {
    let email = email(&input)?;
    let password = input.required("password")?.to_owned();
    let invalid = ApiError::Message(StatusCode::UNAUTHORIZED, "Invalid credentials");
    let user: User = sqlx::query_as("SELECT * FROM users WHERE email = ?")
        .bind(email)
        .fetch_optional(&state.db)
        .await?
        .ok_or(invalid)?;
    let hash = user.password.clone();
    let valid = tokio::task::spawn_blocking(move || bcrypt::verify(password, &hash))
        .await
        .map_err(ApiError::internal)?;
    if !valid.unwrap_or(false) {
        return Err(ApiError::Message(
            StatusCode::UNAUTHORIZED,
            "Invalid credentials",
        ));
    }
    let token = token(&state.tokens, &user)?;
    Ok(Json(
        json!({ "user": user, "access_token": token, "token_type": "bearer" }),
    ))
}

pub async fn me(auth: Auth) -> Json<User> {
    Json(auth.user)
}

pub async fn logout(State(state): State<AppState>, auth: Auth) -> Result<Json<Value>> {
    sqlx::query("INSERT IGNORE INTO revoked_tokens (jti, expires_at) VALUES (?, ?)")
        .bind(auth.claims.jti)
        .bind(auth.claims.exp)
        .execute(&state.db)
        .await?;
    sqlx::query("DELETE FROM revoked_tokens WHERE expires_at < ?")
        .bind(Utc::now().timestamp())
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "message": "Logged out" })))
}
