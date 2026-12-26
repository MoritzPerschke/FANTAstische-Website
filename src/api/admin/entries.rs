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

#[server(prefix = "/api/admin")]
pub async fn update_entry(entry: DatabaseEntry) -> Result<(), ServerFnError> {
    crate::api::auth::require_admin().await?;

    let texts = [&entry.flavor, &entry.shape, &entry.logo, &entry.origin, &entry.design];
    if texts.iter().any(|t| t.as_ref().is_some_and(|s| s.chars().count() > 200)) {
        return Err(ServerFnError::new("text too long (max 200 characters)"));
    }
    if entry.year.is_some_and(|y| !(1900..=2100).contains(&y)) {
        return Err(ServerFnError::new("year looks wrong"));
    }

    let pool = expect_context::<sqlx::SqlitePool>();
    match entry.update(&pool).await {
        Ok(true) => Ok(()),
        Ok(false) => Err(ServerFnError::new("entry not found")),
        Err(e) => {
            tracing::error!(error = %e, id = entry.id, "could not update entry");
            Err(ServerFnError::new("could not save"))
        }
    }
}
