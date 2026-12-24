use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use rust_decimal::Decimal;
use serde_json::{Value, json};
use sqlx::{MySql, MySqlConnection, Transaction};
use uuid::Uuid;

use crate::{
    AppState,
    auth::{Admin, Auth},
    catalog::occupied_slots,
    db,
    error::{ApiError, Result},
    input::Input,
    models::{Booking, BookingWithSession, Package, Session, SessionWithPackage},
};

pub async fn list(State(state): State<AppState>, auth: Auth) -> Result<Json<Value>> {
    let mut tx = state.db.begin().await?;
    let bookings: Vec<Booking> = sqlx::query_as(
        "SELECT * FROM bookings WHERE ? OR user_id = ? ORDER BY created_at DESC, id DESC",
    )
    .bind(auth.user.is_admin())
    .bind(auth.user.id)
    .fetch_all(&mut *tx)
    .await?;
    let sessions = db::sessions_by_id(
        &mut tx,
        bookings.iter().map(|booking| booking.studio_session_id),
    )
    .await?;
    let packages = db::packages_by_id(
        &mut tx,
        sessions.values().map(|session| session.photo_package_id),
    )
    .await?;
    let users = db::users_by_id(&mut tx, bookings.iter().map(|booking| booking.user_id)).await?;
    let bookings: Vec<_> = bookings
        .iter()
        .map(|booking| BookingWithSession {
            booking,
            session: sessions
                .get(&booking.studio_session_id)
                .map(|session| SessionWithPackage {
                    session,
                    package: packages.get(&session.photo_package_id),
                }),
            user: users.get(&booking.user_id),
        })
        .collect();
    Ok(Json(json!(bookings)))
}

pub async fn create(
    State(state): State<AppState>,
    auth: Auth,
    input: Input,
) -> Result<(StatusCode, Json<Value>)> {
    let session_id = input.number("studio_session_id")?;
    let notes = input.string("notes")?;
    if notes.is_some_and(|notes| notes.len() > 65_535) {
        return Err(ApiError::invalid("notes", "The notes are too long."));
    }
    let mut tx = state.db.begin().await?;
    let (package_id, remaining): (u64, u32) = sqlx::query_as(
        "SELECT photo_package_id, remaining_slots FROM studio_sessions WHERE id = ? FOR UPDATE",
    )
    .bind(session_id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or_else(|| {
        ApiError::invalid("studio_session_id", "The selected session does not exist.")
    })?;
    if remaining == 0 {
        return Err(ApiError::no_slots());
    }
    let price: Decimal = sqlx::query_scalar("SELECT price FROM photo_packages WHERE id = ?")
        .bind(package_id)
        .fetch_one(&mut *tx)
        .await?;
    reserve_slot(&mut tx, session_id).await?;
    let id = sqlx::query(
        "INSERT INTO bookings (uuid, reference, user_id, studio_session_id, total_price, status,
         notes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, 'confirmed', ?, UTC_TIMESTAMP(), UTC_TIMESTAMP())",
    ).bind(Uuid::new_v4().to_string()).bind(crate::code("BK", 8)).bind(auth.user.id)
        .bind(session_id).bind(price).bind(notes).execute(&mut *tx).await?.last_insert_id();
    let value = booking_response(&mut tx, id).await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(value)))
}

pub async fn update_status(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
    input: Input,
) -> Result<Json<Value>> {
    let status = input.required("status")?;
    if !matches!(status, "pending" | "confirmed" | "cancelled") {
        return Err(ApiError::invalid(
            "status",
            "Use pending, confirmed, or cancelled.",
        ));
    }
    let (mut tx, booking) = lock_booking(&state, id).await?;
    if booking.status != status {
        if booking.status == "cancelled" {
            reserve_slot(&mut tx, booking.studio_session_id).await?;
        }
        sqlx::query("UPDATE bookings SET status = ?, updated_at = UTC_TIMESTAMP() WHERE id = ?")
            .bind(status)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        if status == "cancelled" {
            release_slot(&mut tx, booking.studio_session_id).await?;
        }
    }
    let value = booking_response(&mut tx, id).await?;
    tx.commit().await?;
    Ok(Json(value))
}

pub async fn delete(
    State(state): State<AppState>,
    _: Admin,
    Path(id): Path<u64>,
) -> Result<Json<Value>> {
    let (mut tx, booking) = lock_booking(&state, id).await?;
    sqlx::query("DELETE FROM bookings WHERE id = ?")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if booking.status != "cancelled" {
        release_slot(&mut tx, booking.studio_session_id).await?;
    }
    tx.commit().await?;
    Ok(Json(json!({ "message": "Booking deleted" })))
}

async fn lock_booking(state: &AppState, id: u64) -> Result<(Transaction<'static, MySql>, Booking)> {
    let session_id: u64 = sqlx::query_scalar("SELECT studio_session_id FROM bookings WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let mut tx = state.db.begin().await?;
    // Acquire the parent lock first, as in booking creation and session deletion.
    sqlx::query_scalar::<_, u64>("SELECT id FROM studio_sessions WHERE id = ? FOR UPDATE")
        .bind(session_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::not_found)?;
    let booking = sqlx::query_as("SELECT * FROM bookings WHERE id = ? FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(ApiError::not_found)?;
    Ok((tx, booking))
}

async fn reserve_slot(db: &mut MySqlConnection, id: u64) -> Result<()> {
    let occupied = occupied_slots(db, id).await?;
    let result = sqlx::query(
        "UPDATE studio_sessions SET remaining_slots = LEAST(remaining_slots - 1, max_slots - ? - 1),
         updated_at = UTC_TIMESTAMP() WHERE id = ? AND remaining_slots > 0 AND max_slots > ?",
    )
    .bind(occupied)
    .bind(id)
    .bind(occupied)
    .execute(db)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ApiError::no_slots());
    }
    Ok(())
}

async fn release_slot(db: &mut MySqlConnection, id: u64) -> Result<()> {
    let occupied = occupied_slots(db, id).await?;
    sqlx::query(
        "UPDATE studio_sessions SET remaining_slots = LEAST(remaining_slots + 1,
         GREATEST(CAST(max_slots AS SIGNED) - CAST(? AS SIGNED), 0)),
         updated_at = UTC_TIMESTAMP() WHERE id = ?",
    )
    .bind(occupied)
    .bind(id)
    .execute(db)
    .await?;
    Ok(())
}

async fn booking_response(db: &mut MySqlConnection, id: u64) -> Result<Value> {
    let booking: Booking = sqlx::query_as("SELECT * FROM bookings WHERE id = ?")
        .bind(id)
        .fetch_one(&mut *db)
        .await?;
    let session: Session = sqlx::query_as("SELECT * FROM studio_sessions WHERE id = ?")
        .bind(booking.studio_session_id)
        .fetch_one(&mut *db)
        .await?;
    let package: Package = sqlx::query_as("SELECT * FROM photo_packages WHERE id = ?")
        .bind(session.photo_package_id)
        .fetch_one(&mut *db)
        .await?;
    Ok(json!(BookingWithSession {
        booking: &booking,
        session: Some(SessionWithPackage {
            session: &session,
            package: Some(&package)
        }),
        user: None,
    }))
}
