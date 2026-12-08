use leptos::prelude::*;
use leptos::server_fn::codec::{MultipartData, MultipartFormData};

#[cfg(feature = "ssr")]
use crate::database::new_entry::NewEntry;

#[server(prefix = "/api/admin", input = MultipartFormData)]
pub async fn upload_csv(data: MultipartData) -> Result<usize, ServerFnError> {
    use crate::api::auth::require_admin;

    const MAX_UPLOAD_BYTES: usize = 3 * 1024 * 1024; // 3MB
    require_admin().await?;

    let mut multipart = data
        .into_inner()
        .ok_or_else(|| ServerFnError::new("no form data"))?;
    let mut bytes = Vec::new();
    while let Some(mut field) = multipart.next_field().await? {
        if field.name() != Some("file") {
            continue;
        }
        while let Some(chunk) = field.chunk().await? {
            if bytes.len() + chunk.len() > MAX_UPLOAD_BYTES {
                return Err(ServerFnError::new(
                    "file too large (max {MAX_UPLOAD_BYTES}MB)",
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
    }
    if bytes.is_empty() {
        return Err(ServerFnError::new("no file uploaded"));
    }

    let entries =
        parse_csv(&bytes).map_err(|s| ServerFnError::new(format!("Failure parsing csv: {s}")))?;

    let pool = expect_context::<sqlx::SqlitePool>();
    NewEntry::insert_many(&pool, &entries).await.map_err(|e| {
        tracing::error!(error = %e, "csv import failed");
        ServerFnError::new("could not save entries")
    })?;

    tracing::info!(count = entries.len(), "csv imported");

    Ok(entries.len())
}

#[cfg(feature = "ssr")]
pub fn parse_csv(bytes: &[u8]) -> Result<Vec<NewEntry>, String> {
    let mut reader = csv::Reader::from_reader(bytes);
    let mut entries = Vec::new();
    for (i, row) in reader.deserialize::<NewEntry>().enumerate() {
        // indexing starts at 0, first row is header
        let entry = row.map_err(|e| {
            tracing::error!("Failed to parse csv row: {e}");
            format!("row {}: {}", i + 2, e)
        })?;
        entries.push(entry);
    }
    Ok(entries)
}
