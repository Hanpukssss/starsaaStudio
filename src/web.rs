use axum::response::Html;
use chrono::{Datelike, Utc};

const LAYOUT: &str = include_str!("../frontend/layout.html");

fn page(title: &str, content: &str) -> Html<String> {
    Html(
        LAYOUT
            .replace("{{title}}", title)
            .replace("{{year}}", &Utc::now().year().to_string())
            .replace("{{content}}", content),
    )
}

pub async fn login() -> Html<String> {
    page(
        "Login | starsaaStudio",
        include_str!("../frontend/login.html"),
    )
}

pub async fn register() -> Html<String> {
    page(
        "Register | starsaaStudio",
        include_str!("../frontend/register.html"),
    )
}

pub async fn dashboard() -> Html<String> {
    page(
        "Dashboard | starsaaStudio",
        include_str!("../frontend/dashboard.html"),
    )
}

pub async fn home() -> Html<String> {
    page(
        "starsaaStudio | Studio Foto Modern",
        include_str!("../frontend/home.html"),
    )
}

pub async fn health() -> Html<&'static str> {
    Html(
        "<!doctype html><html lang=\"en\"><title>Application up</title><p>Application up</p></html>",
    )
}
