use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use rust_decimal::Decimal;
use serde::{Serialize, Serializer};
use sqlx::FromRow;

#[derive(FromRow, Serialize)]
pub struct User {
    pub id: u64,
    pub uuid: String,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<DateTime<Utc>>,
    #[serde(skip)]
    pub password: String,
    pub role: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

#[derive(FromRow, Serialize)]
pub struct Package {
    pub id: u64,
    uuid: String,
    slug: String,
    name: String,
    #[serde(with = "rust_decimal::serde::str")]
    pub price: Decimal,
    duration_minutes: u32,
    description: Option<String>,
    image_url: Option<String>,
    is_active: i8,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(FromRow, Serialize)]
pub struct Session {
    pub id: u64,
    uuid: String,
    code: String,
    pub photo_package_id: u64,
    #[serde(serialize_with = "serialize_date")]
    session_date: NaiveDate,
    #[serde(serialize_with = "serialize_time")]
    start_time: NaiveTime,
    max_slots: u32,
    remaining_slots: u32,
    status: String,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

fn serialize_date<S: Serializer>(date: &NaiveDate, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&format!("{date}T00:00:00.000000Z"))
}

fn serialize_time<S: Serializer>(time: &NaiveTime, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&time.format("%H:%M").to_string())
}

#[derive(FromRow, Serialize)]
pub struct Booking {
    pub id: u64,
    uuid: String,
    reference: String,
    pub user_id: u64,
    pub studio_session_id: u64,
    #[serde(with = "rust_decimal::serde::str")]
    total_price: Decimal,
    pub status: String,
    notes: Option<String>,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct SessionWithPackage<'a> {
    #[serde(flatten)]
    pub session: &'a Session,
    pub package: Option<&'a Package>,
}

#[derive(Serialize)]
pub struct BookingWithSession<'a> {
    #[serde(flatten)]
    pub booking: &'a Booking,
    pub session: Option<SessionWithPackage<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<&'a User>,
}
