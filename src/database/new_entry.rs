#[cfg(feature = "ssr")]
use serde::{Deserialize, Serialize};
#[cfg(feature = "ssr")]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NewEntry {
    pub flavor: Option<String>,
    pub shape: Option<String>,
    pub logo: Option<String>,
    pub origin: Option<String>,
    pub design: Option<String>,
    pub gem: Option<bool>,
    pub year: Option<i16>,
}

#[cfg(feature = "ssr")]
impl NewEntry {
    pub async fn insert_one<'e, E>(executor: E, entry: &NewEntry) -> Result<i64, sqlx::Error>
    where
        E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    {
        let result = sqlx::query(
            "INSERT INTO cans (flavor, shape, logo, origin, design, gem, year)
            VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&entry.flavor)
        .bind(&entry.shape)
        .bind(&entry.logo)
        .bind(&entry.origin)
        .bind(&entry.design)
        .bind(entry.gem)
        .bind(entry.year)
        .execute(executor)
        .await?;

        Ok(result.last_insert_rowid())
    }

    pub async fn insert_many(pool: &sqlx::SqlitePool, entries: &[NewEntry]) -> Result<Vec<i64>, sqlx::Error> {
        let mut tx = pool.begin().await?;
        let mut ids = Vec::with_capacity(entries.len());
        for entry in entries {
            ids.push(Self::insert_one(&mut *tx, entry).await?);
        }
        tx.commit().await?;

        Ok(ids)
    }
}
