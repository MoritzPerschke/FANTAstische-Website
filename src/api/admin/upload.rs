use leptos::prelude::*;
use leptos::server_fn::codec::{MultipartData, MultipartFormData};

#[cfg(feature = "ssr")]
const COLUMNS: [&str; 7] = ["flavor", "shape", "logo", "origin", "design", "gem", "year"];

#[server(prefix = "/api/admin", input = MultipartFormData)]
pub async fn upload_csv(data: MultipartData) -> Result<usize, ServerFnError> {
    use crate::api::auth::require_admin;
    use crate::database::new_entry::NewEntry;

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
fn canonical_column(header: &str) -> Option<&'static str> {
    match header.trim().to_lowercase().as_str() {
        "flavor" | "geschmack" => Some("flavor"),
        "shape" | "dosenform" | "form" => Some("shape"),
        "logo" => Some("logo"),
        "origin" | "herkunft" => Some("origin"),
        "design" => Some("design"),
        "gem" => Some("gem"),
        "year" | "jahr" => Some("year"),
        _ => None, // everything else is ignored
    }
}

/// "ja", "x", "true", "1" → true; "nein", "false", "0" → false; empty → None
#[cfg(feature = "ssr")]
fn parse_bool(s: &str) -> Result<Option<bool>, String> {
    match s.trim().to_lowercase().as_str() {
        "" => Ok(None),
        "true" | "yes" | "ja" | "x" | "1" => Ok(Some(true)),
        "false" | "no" | "nein" | "0" => Ok(Some(false)),
        other => Err(format!("'{other}' is not yes/no")),
    }
}

/// "1998" → Some(1998); empty → None
#[cfg(feature = "ssr")]
fn parse_year(s: &str) -> Result<Option<i16>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let year: i16 = s.parse().map_err(|_| format!("'{s}' is not a year"))?;
    if !(1900..=2100).contains(&year) {
        return Err(format!("{year} looks wrong"));
    }
    Ok(Some(year))
}

#[cfg(feature = "ssr")]
fn parse_csv(bytes: &[u8]) -> Result<Vec<crate::database::new_entry::NewEntry>, String> {
    use crate::database::new_entry::NewEntry;
    use std::collections::HashMap;

    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true) // rows may have different numbers of cells
        .from_reader(bytes);

    // Find which column holds which field; unknown columns are skipped
    let headers = reader
        .headers()
        .map_err(|e| format!("could not read the header row: {e}"))?
        .clone();
    let mut columns: HashMap<&'static str, usize> = HashMap::new();
    for (i, header) in headers.iter().enumerate() {
        if let Some(field) = canonical_column(header) {
            columns.entry(field).or_insert(i);
        }
    }
    let missing: Vec<&str> = COLUMNS
        .iter()
        .copied()
        .filter(|c| !columns.contains_key(c))
        .collect();
    if !missing.is_empty() {
        let found: Vec<&str> = headers.iter().collect();
        return Err(format!(
            "missing columns: {}. Found these headers: {:?}",
            missing.join(", "),
            found
        ));
    }

    let mut entries = Vec::new();
    for (i, record) in reader.records().enumerate() {
        let line = i + 2; // row 1 is the header
        let record = record.map_err(|e| format!("row {line}: {e}"))?;

        // Text of one field's cell, or None if empty
        let get = |field: &str| {
            record
                .get(columns[field])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        };

        let entry = NewEntry {
            flavor: get("flavor"),
            shape: get("shape"),
            logo: get("logo"),
            origin: get("origin"),
            design: get("design"),
            gem: parse_bool(get("gem").as_deref().unwrap_or(""))
                .map_err(|e| format!("row {line}: gem {e}"))?,
            year: parse_year(get("year").as_deref().unwrap_or(""))
                .map_err(|e| format!("row {line}: year {e}"))?,
        };

        // Rows that only have data in the side columns: skip, don't fail
        let is_empty = [
            &entry.flavor,
            &entry.shape,
            &entry.logo,
            &entry.origin,
            &entry.design,
        ]
        .iter()
        .all(|t| t.is_none())
            && entry.gem.is_none()
            && entry.year.is_none();
        if is_empty {
            continue;
        }

        entries.push(entry);
    }

    if entries.is_empty() {
        return Err("the file contains no entries".into());
    }
    Ok(entries)
}
