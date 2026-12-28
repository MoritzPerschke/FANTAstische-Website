use leptos::prelude::*;

use crate::database::entry::DatabaseEntry;

#[server]
pub async fn list_collection() -> Result<Vec<DatabaseEntry>, ServerFnError> {
    let pool = expect_context::<sqlx::SqlitePool>();
    DatabaseEntry::get_all(&pool).await.map_err(|e| {
        tracing::error!(error = %e, "could not load collection");
        ServerFnError::new("could not load collection")
    })
}
