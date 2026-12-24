use std::{
    collections::{BTreeSet, HashMap},
    env,
    str::FromStr,
};

use anyhow::{Context, Result, bail};
use sqlx::{
    FromRow, MySql, MySqlConnection, MySqlPool, QueryBuilder,
    mysql::{MySqlConnectOptions, MySqlPoolOptions, MySqlRow},
};

use crate::models::{Package, Session, User};

pub async fn connect() -> Result<MySqlPool> {
    let options = if let Ok(url) = env::var("DATABASE_URL") {
        MySqlConnectOptions::from_str(&url).context("Invalid DATABASE_URL")?
    } else {
        let driver = env::var("DB_CONNECTION").unwrap_or_else(|_| "mysql".into());
        if !matches!(driver.as_str(), "mysql" | "mariadb") {
            bail!("DB_CONNECTION must be mysql or mariadb");
        }
        MySqlConnectOptions::new()
            .host(&env::var("DB_HOST").unwrap_or_else(|_| "127.0.0.1".into()))
            .port(
                env::var("DB_PORT")
                    .unwrap_or_else(|_| "3306".into())
                    .parse()
                    .context("Invalid DB_PORT")?,
            )
            .username(&env::var("DB_USERNAME").unwrap_or_else(|_| "root".into()))
            .password(&env::var("DB_PASSWORD").unwrap_or_default())
            .database(&env::var("DB_DATABASE").unwrap_or_else(|_| "starsaastudio".into()))
    };
    MySqlPoolOptions::new()
        .max_connections(10)
        .after_connect(|connection, _| {
            Box::pin(async move {
                sqlx::query("SET time_zone = '+00:00'")
                    .execute(connection)
                    .await?;
                Ok(())
            })
        })
        .connect_with(options)
        .await
        .context("Connecting to the studio database")
}

pub async fn migrate(db: &MySqlPool) -> Result<()> {
    sqlx::raw_sql(include_str!("../database/schema.sql"))
        .execute(db)
        .await?;
    let has_image_url: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM information_schema.columns
         WHERE table_schema = DATABASE() AND table_name = 'photo_packages' AND column_name = 'image_url'",
    ).fetch_one(db).await?;
    if has_image_url == 0 {
        let result =
            sqlx::query("ALTER TABLE photo_packages ADD COLUMN image_url VARCHAR(255) NULL")
                .execute(db)
                .await;
        if let Err(error) = result {
            let duplicate_column = error
                .as_database_error()
                .and_then(|error| error.try_downcast_ref::<sqlx::mysql::MySqlDatabaseError>())
                .is_some_and(|error| error.number() == 1060);
            if !duplicate_column {
                return Err(error.into());
            }
        }
    }
    Ok(())
}

pub async fn packages_by_id(
    db: &mut MySqlConnection,
    ids: impl Iterator<Item = u64>,
) -> sqlx::Result<HashMap<u64, Package>> {
    let rows = rows_by_id::<Package>(db, "SELECT * FROM photo_packages WHERE id IN (", ids).await?;
    Ok(rows
        .into_iter()
        .map(|package| (package.id, package))
        .collect())
}

pub async fn sessions_by_id(
    db: &mut MySqlConnection,
    ids: impl Iterator<Item = u64>,
) -> sqlx::Result<HashMap<u64, Session>> {
    let rows =
        rows_by_id::<Session>(db, "SELECT * FROM studio_sessions WHERE id IN (", ids).await?;
    Ok(rows
        .into_iter()
        .map(|session| (session.id, session))
        .collect())
}

pub async fn users_by_id(
    db: &mut MySqlConnection,
    ids: impl Iterator<Item = u64>,
) -> sqlx::Result<HashMap<u64, User>> {
    let rows = rows_by_id::<User>(db, "SELECT * FROM users WHERE id IN (", ids).await?;
    Ok(rows.into_iter().map(|user| (user.id, user)).collect())
}

async fn rows_by_id<T>(
    db: &mut MySqlConnection,
    select: &'static str,
    ids: impl Iterator<Item = u64>,
) -> sqlx::Result<Vec<T>>
where
    T: for<'row> FromRow<'row, MySqlRow> + Unpin + Send,
{
    let ids: Vec<_> = ids.collect::<BTreeSet<_>>().into_iter().collect();
    let mut rows = Vec::new();
    for ids in ids.chunks(1000) {
        let mut query = QueryBuilder::<MySql>::new(select);
        let mut separated = query.separated(", ");
        for id in ids {
            separated.push_bind(*id);
        }
        query.push(")");
        rows.extend(
            query
                .build_query_as::<T>()
                .persistent(false)
                .fetch_all(&mut *db)
                .await?,
        );
    }
    Ok(rows)
}
