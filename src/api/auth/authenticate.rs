use leptos::prelude::*;
use leptos::server_fn::ServerFnError;
#[cfg(feature = "ssr")]
use sqlx::SqlitePool;

#[server(prefix = "/api/login")]
pub async fn login(password: String) -> Result<(), ServerFnError> {
    use std::time::{Duration, Instant};
    const LOGIN_TIME: Duration = Duration::from_secs(2);

    static LOGIN_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = LOGIN_LOCK.lock().await;
    let start = Instant::now();

    let result = try_login(password).await;

    tokio::time::sleep(LOGIN_TIME.saturating_sub(start.elapsed())).await;
    result
}

#[cfg(feature = "ssr")]
async fn try_login(password: String) -> Result<(), ServerFnError> {
    let ok = tokio::task::spawn_blocking(move || verify_password(&password))
        .await
        .unwrap_or(false);

    if !ok {
        tracing::warn!("failed admin login attempt");
        return Err(ServerFnError::new("could not verify password"));
    }

    let pool = expect_context::<sqlx::SqlitePool>();
    let token = create_session(&pool).await.map_err(|e| {
        tracing::error!(error = %e, "could not create session");
        ServerFnError::new("login failed")
    })?;

    // token valid for 12h
    set_session_cookie(&token)?;
    tracing::info!("admin logged in");

    Ok(())
}

#[cfg(feature = "ssr")]
fn verify_password(password: &str) -> bool {
    use argon2::{Argon2, PasswordHash, PasswordVerifier};
    const ADMIN_HASH_KEY: &str = "ADMIN_PASSWORD_HASH";

    let Ok(hash) = std::env::var(ADMIN_HASH_KEY) else {
        tracing::error!("{ADMIN_HASH_KEY} not set");
        return false;
    };
    let Ok(parsed) = PasswordHash::new(&hash) else {
        tracing::error!("{ADMIN_HASH_KEY} is not a valid argon2 hash");
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

#[cfg(feature = "ssr")]
async fn create_session(pool: &SqlitePool) -> Result<String, ServerFnError> {
    use crate::auth::{hash_token, SESSION_LIFETIME_SECS};

    let token = hex::encode(rand::random::<[u8; 16]>());
    sqlx::query("INSERT INTO sessions (token_hash, expires_at) VALUES (?, datetime('now', ?))")
        .bind(hash_token(&token))
        .bind(format!("+{} seconds", SESSION_LIFETIME_SECS))
        .execute(pool)
        .await?;
    Ok(token)
}

#[cfg(feature = "ssr")]
fn set_session_cookie(value: &str) -> Result<(), ServerFnError> {
    use crate::auth::{SESSION_COOKIE, SESSION_LIFETIME_SECS};
    use axum::http::{header, HeaderValue};

    let cookie = format!(
        "{SESSION_COOKIE}={value}; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age={SESSION_LIFETIME_SECS}",
    );

    let resp = expect_context::<leptos_axum::ResponseOptions>();
    resp.insert_header(header::SET_COOKIE, HeaderValue::from_str(&cookie)?);

    Ok(())
}

#[cfg(feature = "ssr")]
fn clear_session_cookie() -> Result<(), ServerFnError> {
    use crate::auth::SESSION_COOKIE;
    // Max-Age=0 tells the browser to delete the cookie
    write_cookie(&format!(
        "{SESSION_COOKIE}=; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=0"
    ))
}

#[cfg(feature = "ssr")]
fn write_cookie(cookie: &str) -> Result<(), ServerFnError> {
    use axum::http::{header, HeaderValue};
    let resp = expect_context::<leptos_axum::ResponseOptions>();
    resp.insert_header(header::SET_COOKIE, HeaderValue::from_str(cookie)?);
    Ok(())
}
