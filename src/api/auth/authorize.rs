use axum_extra::extract::CookieJar;
use leptos::server_fn::ServerFnError;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

/// `__Host-` prefix: browsers only accept it with Secure, Path=/ and no Domain.
pub const SESSION_COOKIE: &str = "__Host-admin_session";
/// session timeout is 12h
pub const SESSION_LIFETIME_SECS: u32 = 12 * 60 * 60;

/// The database should only ever store the hash, not the token
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub async fn session_valid(pool: &SqlitePool, jar: &CookieJar) -> Result<bool, ServerFnError> {

    let Some(cookie) = jar.get(SESSION_COOKIE) else {
        return Ok(false)
    };
    let result = sqlx::query_scalar::<_, i64>(
        "SELECT 1 FROM sessions WHERE token_hash = ? AND expires_at > datetime('now')"
    )
    .bind(hash_token(cookie.value()))
    .fetch_optional(pool)
    .await;

    match result {
        Ok(found) => Ok(found.is_some()),
        Err(e) => {
            tracing::error!(error = %e, "session token lookup failed");
            Ok(false)
        }
    }
}

#[cfg(feature = "ssr")]
pub async fn require_admin() -> Result<(), ServerFnError> {
    use leptos::{context::use_context, reactive::owner::expect_context};

    let jar: CookieJar = leptos_axum::extract().await?;
    let pool = expect_context::<SqlitePool>();

    if session_valid(&pool, &jar).await? {
        return Ok(());
    }
        if let Some(resp) = use_context::<leptos_axum::ResponseOptions>() {
        resp.set_status(axum::http::StatusCode::UNAUTHORIZED);
    }

    Err(ServerFnError::new("not authorized"))
}
