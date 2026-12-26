use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct DatabaseEntry {
    #[cfg_attr(feature = "ssr", sqlx(rename = "_id"))]
    pub id: i32,
    pub flavor: Option<String>,
    pub shape: Option<String>,
    pub logo: Option<String>,
    pub origin: Option<String>,
    pub design: Option<String>,
    pub gem: Option<bool>,
    pub year: Option<i16>,
    pub image_path: Option<String>,
}

#[cfg(feature = "ssr")]
impl DatabaseEntry {
    pub async fn get_all(pool: &sqlx::SqlitePool) -> Result<Vec<DatabaseEntry>, sqlx::Error> {
        match sqlx::query_as::<_, DatabaseEntry>("SELECT * FROM cans ORDER BY _id")
            .fetch_all(pool)
            .await
        {
            Ok(vec) => Ok(vec),
            Err(e) => {
                tracing::error!("Failed to get entries from DB: {e}");
                Ok(Vec::new())
            }
        }
    }

    pub async fn update(&self, pool: &sqlx::SqlitePool) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            "UPDATE cans
            SET flavor = ?,
                shape = ?,
                logo = ?,
                origin = ?,
                design = ?,
                gem = ?,
                year = ?,
                image_path = ?
            WHERE _id = ?",
        )
        .bind(&self.flavor)
        .bind(&self.shape)
        .bind(&self.logo)
        .bind(&self.origin)
        .bind(&self.design)
        .bind(self.gem)
        .bind(self.year)
        .bind(self.id)
        .bind(&self.image_path)
        .execute(pool)
        .await?;
        Ok(result.rows_affected() == 1)
    }
}
