use std::env;

use anyhow::{Context, Result, bail};
use sqlx::{MySqlConnection, MySqlPool};
use uuid::Uuid;

use crate::auth::password_hash;

fn account_config() -> Result<(String, String)> {
    let email = env::var("ADMIN_EMAIL").context("Set ADMIN_EMAIL")?;
    if email.len() > 255 || !email_address::EmailAddress::is_valid(&email) {
        bail!("ADMIN_EMAIL must be a valid email address");
    }
    Ok((email, configured_password("ADMIN_PASSWORD")?))
}

fn configured_password(key: &str) -> Result<String> {
    let password = env::var(key).with_context(|| format!("Set {key}"))?;
    if password.chars().count() < 8 || password.len() > 72 || password.contains('\0') {
        bail!(
            "{key} must have at least 8 characters and at most 72 bytes, without null characters"
        );
    }
    Ok(password)
}

pub async fn create_admin(db: &MySqlPool, cost: u32) -> Result<()> {
    let (email, password) = account_config()?;
    let hash = password_hash(password, cost).await?;
    insert_user(
        &mut *db.acquire().await?,
        "Admin Studio",
        &email,
        &hash,
        "admin",
    )
    .await
    .context("Creating admin account. The email must be unused.")?;
    println!("Admin account created.");
    Ok(())
}

async fn insert_user(
    db: &mut MySqlConnection,
    name: &str,
    email: &str,
    hash: &str,
    role: &str,
) -> sqlx::Result<u64> {
    let result = sqlx::query(
        "INSERT INTO users (uuid, name, email, password, role, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, UTC_TIMESTAMP(), UTC_TIMESTAMP())",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(name)
    .bind(email)
    .bind(hash)
    .bind(role)
    .execute(db)
    .await?;
    Ok(result.last_insert_id())
}

pub async fn seed_demo(db: &MySqlPool, cost: u32) -> Result<()> {
    let (admin, admin_password) = account_config()?;
    let customer = "customer@starsaa.test";
    if admin.eq_ignore_ascii_case(customer) {
        bail!("ADMIN_EMAIL must differ from the demo customer email");
    }
    let admin_hash = password_hash(admin_password, cost).await?;
    let customer_hash = password_hash(configured_password("DEMO_CUSTOMER_PASSWORD")?, cost).await?;
    let mut tx = db.begin().await?;
    for (name, email, hash, role) in [
        ("Admin Studio", admin.as_str(), admin_hash.as_str(), "admin"),
        (
            "Customer Demo",
            customer,
            customer_hash.as_str(),
            "customer",
        ),
    ] {
        match insert_user(&mut tx, name, email, hash, role).await {
            Ok(_) => {}
            Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
                let existing_role: String =
                    sqlx::query_scalar("SELECT role FROM users WHERE email = ?")
                        .bind(email)
                        .fetch_one(&mut *tx)
                        .await?;
                if existing_role != role {
                    bail!("Existing account {email} has a different role");
                }
            }
            Err(error) => return Err(error.into()),
        }
    }

    for (slug, name, price, duration, description, image) in [
        (
            "portrait-basic",
            "Portrait Basic",
            500_000u32,
            60u32,
            "Sesi potret pribadi dengan 10 hasil edit.",
            "photo-1524504388940-b1c1722653e1",
        ),
        (
            "family-deluxe",
            "Family Deluxe",
            850_000,
            90,
            "Sesi keluarga hingga 6 orang, 15 hasil edit.",
            "photo-1520854221050-0f4caff449fb",
        ),
    ] {
        sqlx::query(
            "INSERT INTO photo_packages (uuid, slug, name, price, duration_minutes, description, image_url,
             is_active, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, TRUE, UTC_TIMESTAMP(), UTC_TIMESTAMP())
             ON DUPLICATE KEY UPDATE id = id",
        ).bind(Uuid::new_v4().to_string()).bind(slug).bind(name).bind(price).bind(duration).bind(description)
            .bind(format!("https://images.unsplash.com/{image}?auto=format&fit=crop&w=900&q=80"))
            .execute(&mut *tx).await?;
    }

    let session = sqlx::query(
        "INSERT IGNORE INTO studio_sessions (uuid, code, photo_package_id, session_date, start_time, max_slots,
         remaining_slots, status, created_at, updated_at)
         SELECT ?, 'SS-DEMO01', id, DATE_ADD(UTC_DATE(), INTERVAL 1 DAY), '10:00:00', 3, 2, 'scheduled',
         UTC_TIMESTAMP(), UTC_TIMESTAMP() FROM photo_packages WHERE slug = 'portrait-basic'",
    ).bind(Uuid::new_v4().to_string()).execute(&mut *tx).await?;
    if session.rows_affected() == 1 {
        sqlx::query(
            "INSERT INTO bookings (uuid, reference, user_id, studio_session_id, total_price, status,
             notes, created_at, updated_at)
             SELECT ?, ?, users.id, studio_sessions.id, photo_packages.price, 'confirmed', 'Sample booking',
             UTC_TIMESTAMP(), UTC_TIMESTAMP() FROM users JOIN studio_sessions ON studio_sessions.id = ?
             JOIN photo_packages ON photo_packages.id = studio_sessions.photo_package_id WHERE users.email = ?",
        ).bind(Uuid::new_v4().to_string()).bind(crate::code("BK", 8)).bind(session.last_insert_id())
            .bind(customer).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    println!("Demo data ready.");
    Ok(())
}
