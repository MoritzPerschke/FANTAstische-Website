use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct DatabaseEntry {
    #[cfg_attr(feature = "ssr", sqlx(rename = "_id"))]
    id: i32,
    pub flavor: Option<String>,
    pub shape: Option<String>,
    pub logo: Option<String>,
    pub origin: Option<String>,
    pub design: Option<String>,
    pub gem: Option<bool>,
    pub year: Option<i16>,
}

#[cfg(feature = "ssr")]
impl DatabaseEntry {
    pub async fn get_all(pool: &sqlx::SqlitePool) -> Result<Vec<DatabaseEntry>, sqlx::Error> {
        match sqlx::query_as::<_, DatabaseEntry>("SELECT * FROM cans ORDER BY _id")
            .fetch_all(pool)
            .await {
            Ok(vec) => Ok(vec),
            Err(e) => {
                tracing::error!("Failed to get entries from DB: {e}");
                Ok(Vec::new())
            }
        }
    }
}

