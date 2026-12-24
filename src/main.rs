mod auth;
mod bookings;
mod catalog;
mod db;
mod error;
mod input;
mod models;
mod seed;
mod web;

use std::{env, path::PathBuf, sync::Arc};

use anyhow::{Context, Result, bail};
use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderValue, header},
    routing::{get, patch, post},
};
use sqlx::MySqlPool;
use tower_http::{
    cors::{AllowHeaders, AllowMethods, Any, CorsLayer},
    services::{ServeDir, ServeFile},
    set_header::SetResponseHeaderLayer,
};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: MySqlPool,
    tokens: Arc<auth::TokenConfig>,
    bcrypt_rounds: u32,
    storage: Arc<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    if let Err(error) = dotenvy::dotenv() {
        if !error.not_found() {
            return Err(error.into());
        }
    }
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_else(|| "serve".into());
    if args.next().is_some()
        || !matches!(
            command.as_str(),
            "serve" | "migrate" | "create-admin" | "seed-demo"
        )
    {
        bail!("Usage: starsaastudio [serve|migrate|create-admin|seed-demo]");
    }

    let db = db::connect().await?;
    db::migrate(&db)
        .await
        .context("Preparing the MySQL schema")?;
    if command == "migrate" {
        println!("Database schema ready.");
        return Ok(());
    }

    let bcrypt_rounds: u32 = env::var("BCRYPT_ROUNDS")
        .unwrap_or_else(|_| "12".into())
        .parse()
        .context("Invalid BCRYPT_ROUNDS")?;
    if !(4..=16).contains(&bcrypt_rounds) {
        bail!("BCRYPT_ROUNDS must be between 4 and 16");
    }
    if command == "create-admin" {
        seed::create_admin(&db, bcrypt_rounds).await?;
        return Ok(());
    }
    if command == "seed-demo" {
        seed::seed_demo(&db, bcrypt_rounds).await?;
        return Ok(());
    }

    let secret = env::var("JWT_SECRET").context("Set JWT_SECRET in .env")?;
    if secret.len() < 32 {
        bail!("JWT_SECRET must contain at least 32 bytes");
    }
    let ttl: i64 = env::var("JWT_TTL")
        .unwrap_or_else(|_| "60".into())
        .parse()
        .context("Invalid JWT_TTL")?;
    let ttl_seconds = ttl
        .checked_mul(60)
        .filter(|seconds| (60..=31_536_000).contains(seconds))
        .context("JWT_TTL must be between 1 and 525600 minutes")?;
    let storage =
        PathBuf::from(env::var_os("STORAGE_DIR").unwrap_or_else(|| "storage/app/public".into()));
    tokio::fs::create_dir_all(storage.join("packages"))
        .await
        .context("Preparing the upload directory")?;
    let state = AppState {
        db,
        tokens: Arc::new(auth::TokenConfig::new(secret.as_bytes(), ttl_seconds)),
        bcrypt_rounds,
        storage: Arc::new(storage),
    };
    let bind = env::var("APP_BIND").unwrap_or_else(|_| "127.0.0.1:8000".into());
    let listener = tokio::net::TcpListener::bind(&bind)
        .await
        .with_context(|| format!("Binding to {bind}"))?;
    println!(
        "starsaaStudio listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, router(state)).await?;
    Ok(())
}

fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me))
        .route("/auth/logout", post(auth::logout))
        .route(
            "/packages",
            get(catalog::packages).post(catalog::create_package),
        )
        .route(
            "/packages/{key}",
            get(catalog::package)
                .put(catalog::update_package)
                .post(catalog::update_package_form)
                .delete(catalog::delete_package),
        )
        .route(
            "/sessions",
            get(catalog::sessions).post(catalog::create_session),
        )
        .route(
            "/sessions/{key}",
            get(catalog::session)
                .put(catalog::update_session)
                .delete(catalog::delete_session),
        )
        .route("/bookings", get(bookings::list).post(bookings::create))
        .route("/bookings/{id}/status", patch(bookings::update_status))
        .route("/bookings/{id}", axum::routing::delete(bookings::delete))
        .fallback(|| async { error::ApiError::not_found() })
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(AllowMethods::mirror_request())
                .allow_headers(AllowHeaders::mirror_request()),
        );

    Router::new()
        .route("/", get(web::home))
        .route("/login", get(web::login))
        .route("/register", get(web::register))
        .route("/dashboard", get(web::dashboard))
        .route("/user-dashboard", get(web::home))
        .route("/up", get(web::health))
        .nest("/api", api)
        .nest_service("/assets", ServeDir::new("public/build"))
        .nest_service("/storage", ServeDir::new(state.storage.as_ref()))
        .route_service("/favicon.ico", ServeFile::new("public/favicon.ico"))
        .route_service("/robots.txt", ServeFile::new("public/robots.txt"))
        .layer(DefaultBodyLimit::max(3 * 1024 * 1024))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .with_state(state)
}

fn code(prefix: &str, length: usize) -> String {
    // Encode random UUID bits in base 36 so identifiers keep the original format.
    const ALPHABET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut random = Uuid::new_v4().as_u128();
    let suffix: String = (0..length)
        .map(|_| {
            let character = ALPHABET[(random % 36) as usize] as char;
            random /= 36;
            character
        })
        .collect();
    format!("{prefix}-{suffix}")
}
