use leptos::prelude::*;

use crate::database::entry::DatabaseEntry;

#[server(prefix = "/api/admin")]
pub async fn list_entries() -> Result<Vec<DatabaseEntry>, ServerFnError> {
    crate::api::auth::require_admin().await?;

    let pool = expect_context::<sqlx::SqlitePool>();
    DatabaseEntry::get_all(&pool).await.map_err(|e| {
        tracing::error!(error = %e, "could not load entries");
        ServerFnError::new("could not load entries")
    })
}
