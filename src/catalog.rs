use std::io::Cursor;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use chrono::{NaiveDate, NaiveTime};
use image::{ImageFormat, ImageReader, Limits};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::MySqlConnection;
use uuid::Uuid;

use crate::{
    AppState,
    auth::{Admin, Auth},
    error::{ApiError, Result},
    input::Input,
    models::{Package, Session, SessionWithPackage},
};

const MAX_IMAGE_SIZE: usize = 2048 * 1024;

pub async fn packages(
    State(state): State<AppState>,
    auth: std::result::Result<Auth, ApiError>,
) -> Result<Json<Vec<Package>>> {
    let admin = match auth {
        Ok(auth) => auth.user.is_admin(),
        Err(ApiError::Message(StatusCode::UNAUTHORIZED, _)) => false,
        Err(error) => return Err(error),
    };
    let packages = sqlx::query_as(
        "SELECT * FROM photo_packages WHERE ? OR is_active = TRUE ORDER BY created_at DESC, id DESC",
    ).bind(admin).fetch_all(&state.db).await?;
    Ok(Json(packages))
}

pub async fn package(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Package>> {
    let package = sqlx::query_as("SELECT * FROM photo_packages WHERE slug = ?")
        .bind(slug)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok(Json(package))
}

pub async fn create_package(
    State(state): State<AppState>,
    _: Admin,
    input: Input,
) -> Result<(StatusCode, Json<Package>)> {
    Ok((
        StatusCode::CREATED,
        save_package(&state, None, input).await?,
    ))
}

pub async fn update_package(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
    input: Input,
) -> Result<Json<Package>> {
    save_package(&state, Some(id), input).await
}

pub async fn update_package_form(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
    input: Input,
) -> Result<Json<Package>> {
    if !input
        .string("_method")?
        .is_some_and(|method| method.eq_ignore_ascii_case("put"))
    {
        return Err(ApiError::Message(
            StatusCode::METHOD_NOT_ALLOWED,
            "Method not allowed",
        ));
    }
    save_package(&state, Some(id), input).await
}

async fn save_package(
    state: &AppState,
    id: Option<u64>,
    mut input: Input,
) -> Result<Json<Package>> {
    let image = input.image.take();
    let name = input.required("name")?;
    if name.chars().count() > 255 {
        return Err(ApiError::invalid(
            "name",
            "The name must be at most 255 characters.",
        ));
    }
    let price: Decimal = input.number("price")?;
    if price < Decimal::ZERO || price.round_dp(2) >= Decimal::new(10_000_000_000, 0) {
        return Err(ApiError::invalid(
            "price",
            "Enter a price from 0 to 9999999999.99.",
        ));
    }
    let duration: u32 = input.number("duration_minutes")?;
    if duration < 15 {
        return Err(ApiError::invalid(
            "duration_minutes",
            "The minimum duration is 15 minutes.",
        ));
    }
    let description = input.string("description")?;
    let active = input.boolean("is_active", true)?;
    let suffix = Uuid::new_v4().simple().to_string();
    let base = slug::slugify(name.replace('@', " at "));
    let base: String = base.chars().take(238).collect();
    let slug = slug::slugify(format!("{base}-{}", &suffix[..16]));
    let image_path = match image {
        Some(bytes) => Some(store_image(state, bytes).await?),
        None if input.has_value("image") => {
            return Err(ApiError::invalid("image", "Upload a valid image."));
        }
        None => None,
    };

    let result =
        async {
            let mut tx = state.db.begin().await?;
            let id =
                if let Some(id) = id {
                    sqlx::query_scalar::<_, u64>(
                        "SELECT id FROM photo_packages WHERE id = ? FOR UPDATE",
                    )
                    .bind(id)
                    .fetch_optional(&mut *tx)
                    .await?
                    .ok_or_else(ApiError::not_found)?;
                    sqlx::query(
                "UPDATE photo_packages SET name = ?, slug = ?, price = ?, duration_minutes = ?,
                 description = ?, is_active = ?, image_url = COALESCE(?, image_url),
                 updated_at = UTC_TIMESTAMP() WHERE id = ?",
            )
            .bind(name).bind(&slug).bind(price).bind(duration).bind(description)
            .bind(active).bind(&image_path).bind(id).execute(&mut *tx).await?;
                    id
                } else {
                    sqlx::query(
                "INSERT INTO photo_packages (uuid, slug, name, price, duration_minutes, description,
                 is_active, image_url, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, UTC_TIMESTAMP(), UTC_TIMESTAMP())",
            )
            .bind(Uuid::new_v4().to_string()).bind(&slug).bind(name).bind(price)
            .bind(duration).bind(description).bind(active).bind(&image_path)
            .execute(&mut *tx).await?.last_insert_id()
                };
            let package = sqlx::query_as("SELECT * FROM photo_packages WHERE id = ?")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
            Ok::<_, ApiError>((package, tx))
        }
        .await;

    match result {
        Ok((package, tx)) => {
            tx.commit().await?;
            Ok(Json(package))
        }
        Err(error) => {
            if let Some(path) = image_path {
                if let Err(error) = tokio::fs::remove_file(state.storage.join(path)).await {
                    eprintln!("{error}");
                }
            }
            Err(error)
        }
    }
}

async fn store_image(state: &AppState, bytes: Vec<u8>) -> Result<String> {
    if bytes.len() > MAX_IMAGE_SIZE {
        return Err(ApiError::invalid(
            "image",
            "The image must be at most 2048 KB.",
        ));
    }
    let (extension, bytes) = tokio::task::spawn_blocking(move || {
        let invalid = || {
            ApiError::invalid(
                "image",
                "Upload a valid JPEG, PNG, BMP, GIF, or WebP image.",
            )
        };
        let mut reader = ImageReader::new(Cursor::new(&bytes))
            .with_guessed_format()
            .map_err(|_| invalid())?;
        let extension = match reader.format() {
            Some(ImageFormat::Jpeg) => "jpg",
            Some(ImageFormat::Png) => "png",
            Some(ImageFormat::Bmp) => "bmp",
            Some(ImageFormat::Gif) => "gif",
            Some(ImageFormat::WebP) => "webp",
            _ => return Err(invalid()),
        };
        let mut limits = Limits::default();
        limits.max_image_width = Some(8192);
        limits.max_image_height = Some(8192);
        limits.max_alloc = Some(128 * 1024 * 1024);
        reader.limits(limits);
        reader.decode().map_err(|_| invalid())?;
        Ok((extension, bytes))
    })
    .await
    .map_err(ApiError::internal)??;
    let path = format!("packages/{}.{extension}", Uuid::new_v4().simple());
    tokio::fs::write(state.storage.join(&path), bytes)
        .await
        .map_err(ApiError::internal)?;
    Ok(path)
}

pub async fn delete_package(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
) -> Result<Json<Value>> {
    let result = sqlx::query("DELETE FROM photo_packages WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(Json(json!({ "message": "Package deleted" })))
}

pub async fn sessions(State(state): State<AppState>) -> Result<Json<Value>> {
    let mut tx = state.db.begin().await?;
    let sessions: Vec<Session> =
        sqlx::query_as("SELECT * FROM studio_sessions ORDER BY session_date, start_time, id")
            .fetch_all(&mut *tx)
            .await?;
    let packages = crate::db::packages_by_id(
        &mut tx,
        sessions.iter().map(|session| session.photo_package_id),
    )
    .await?;
    let sessions: Vec<_> = sessions
        .iter()
        .map(|session| SessionWithPackage {
            session,
            package: packages.get(&session.photo_package_id),
        })
        .collect();
    Ok(Json(json!(sessions)))
}

pub async fn session(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<Value>> {
    let mut tx = state.db.begin().await?;
    let session: Session = sqlx::query_as("SELECT * FROM studio_sessions WHERE code = ?")
        .bind(code)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let package = sqlx::query_as("SELECT * FROM photo_packages WHERE id = ?")
        .bind(session.photo_package_id)
        .fetch_optional(&mut *tx)
        .await?;
    Ok(Json(json!(SessionWithPackage {
        session: &session,
        package: package.as_ref()
    })))
}

pub async fn create_session(
    State(state): State<AppState>,
    _: Admin,
    input: Input,
) -> Result<(StatusCode, Json<Session>)> {
    Ok((
        StatusCode::CREATED,
        save_session(&state, None, input).await?,
    ))
}

pub async fn update_session(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
    input: Input,
) -> Result<Json<Session>> {
    save_session(&state, Some(id), input).await
}

async fn save_session(state: &AppState, id: Option<u64>, input: Input) -> Result<Json<Session>> {
    let package_id: u64 = input.number("photo_package_id")?;
    let raw_date = input.required("session_date")?;
    let date = NaiveDate::parse_from_str(raw_date, "%Y-%m-%d")
        .or_else(|_| chrono::DateTime::parse_from_rfc3339(raw_date).map(|date| date.date_naive()))
        .map_err(|_| ApiError::invalid("session_date", "Enter a valid date."))?;
    let raw_time = input.required("start_time")?;
    let time = NaiveTime::parse_from_str(raw_time, "%H:%M")
        .ok()
        .filter(|time| time.format("%H:%M").to_string() == raw_time)
        .ok_or_else(|| ApiError::invalid("start_time", "Use the HH:MM time format."))?;
    let max_slots: u32 = input.number("max_slots")?;
    if max_slots == 0 {
        return Err(ApiError::invalid(
            "max_slots",
            "At least one slot is required.",
        ));
    }
    let status = input.string("status")?;
    if status.is_some_and(|status| status.chars().count() > 255) {
        return Err(ApiError::invalid(
            "status",
            "The status must be at most 255 characters.",
        ));
    }

    let mut tx = state.db.begin().await?;
    sqlx::query_scalar::<_, u64>("SELECT id FROM photo_packages WHERE id = ? LOCK IN SHARE MODE")
        .bind(package_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            ApiError::invalid("photo_package_id", "The selected package does not exist.")
        })?;
    let id = if let Some(id) = id {
        let (old_max, remaining): (u32, u32) = sqlx::query_as(
            "SELECT max_slots, remaining_slots FROM studio_sessions WHERE id = ? FOR UPDATE",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::not_found)?;
        let occupied = occupied_slots(&mut tx, id).await?;
        let remaining = (i64::from(remaining) + i64::from(max_slots) - i64::from(old_max))
            .clamp(0, i64::from(max_slots.saturating_sub(occupied))) as u32;
        sqlx::query(
            "UPDATE studio_sessions SET photo_package_id = ?, session_date = ?, start_time = ?,
             max_slots = ?, remaining_slots = ?, status = COALESCE(?, status), updated_at = UTC_TIMESTAMP() WHERE id = ?",
        ).bind(package_id).bind(date).bind(time).bind(max_slots).bind(remaining).bind(status).bind(id)
            .execute(&mut *tx).await?;
        id
    } else {
        sqlx::query(
            "INSERT INTO studio_sessions (uuid, code, photo_package_id, session_date, start_time, max_slots,
             remaining_slots, status, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, UTC_TIMESTAMP(), UTC_TIMESTAMP())",
        ).bind(Uuid::new_v4().to_string()).bind(crate::code("SS", 6)).bind(package_id).bind(date).bind(time)
            .bind(max_slots).bind(max_slots).bind(status.unwrap_or("scheduled"))
            .execute(&mut *tx).await?.last_insert_id()
    };
    let session = sqlx::query_as("SELECT * FROM studio_sessions WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Json(session))
}

pub async fn occupied_slots(db: &mut MySqlConnection, id: u64) -> Result<u32> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bookings WHERE studio_session_id = ? AND status <> 'cancelled'",
    )
    .bind(id)
    .fetch_one(db)
    .await?;
    Ok(u32::try_from(count).unwrap_or(u32::MAX))
}

pub async fn delete_session(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
) -> Result<Json<Value>> {
    let result = sqlx::query("DELETE FROM studio_sessions WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::not_found());
    }
    Ok(Json(json!({ "message": "Session deleted" })))
}
