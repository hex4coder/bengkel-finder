use async_trait::async_trait;
use sqlx::{PgPool};

use crate::domain::{bengkel::Bengkel, repository::{BengkelRepository, RepositoryError}};

pub struct PostgreBengkelRepository {
    pub pool: PgPool
}

impl PostgreBengkelRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}



// petakan database row ke entity

pub struct BengkelRow {
    id: i64,
    nama: String,
    lokasi: String,
    latitude: f64,
    longitude: f64,
}

impl From<BengkelRow> for Bengkel {
    fn from(r: BengkelRow) -> Self {
        Self { id: r.id, nama: r.nama, lokasi: r.lokasi, latitude: r.latitude, longitude: r.longitude }
    }
}


// hasil pencarian terdekat
pub struct NearbyRow {
    id: i64,
    nama: String,
    lokasi: String,
    latitude: f64,
    longitude: f64,
    pub jarak_meter: f64,
}


// helper untuk mengubah sqlx error ke RepositoryError
fn db_err(err: sqlx::Error) -> RepositoryError {
    RepositoryError::Database(err.to_string())
}


#[async_trait]
impl BengkelRepository for PostgreBengkelRepository {
    async fn find_all(&self) -> Result<Vec<Bengkel>, RepositoryError> {
        let rows = sqlx::query_file_as!(
            BengkelRow,
            "src/infrastructure/sql/bengkel/find_all.sql"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;

        Ok(rows.into_iter().map(Into::into).collect())
    }


    async fn find_by_id(&self, id: i64) -> Result<Option<Bengkel>, RepositoryError> {
        let row = sqlx::query_file_as!(
            BengkelRow,
            "src/infrastructure/sql/bengkel/find_by_id.sql",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(db_err)?;

        Ok(row.map(Into::into))
    }


    async fn save(&self, bengkel: &Bengkel) -> Result<i64, RepositoryError> {
        let id = sqlx::query_file_scalar!(
            "src/infrastructure/sql/bengkel/insert.sql",
            bengkel.nama,
            bengkel.lokasi,
            bengkel.longitude,
            bengkel.latitude
        ).fetch_one(&self.pool)
        .await
        .map_err(db_err)?;
        Ok(id)
    }


    async fn update(&self, id: i64, bengkel: &Bengkel) -> Result<bool, RepositoryError> {
let result = sqlx::query_file!(
            "src/infrastructure/sql/bengkel/update.sql",
            bengkel.nama,
            bengkel.lokasi,
            bengkel.longitude,
            bengkel.latitude,
            bengkel.id
        )
        .execute(&self.pool)
        .await
        .map_err(db_err)?;

        Ok(result.rows_affected() > 0)
    }


    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
  let result = sqlx::query_file!(
            "src/infrastructure/sql/bengkel/delete.sql",
            id
        )
        .execute(&self.pool)
        .await
        .map_err(db_err)?;

        Ok(result.rows_affected() > 0)
    }


    async fn find_nearby(
        &self,
        latitude: f64,
        longitude: f64,
        radius_meter: f64,
        limit: i64
    ) -> Result<Vec<(Bengkel, f64)>, RepositoryError> {
     let rows = sqlx::query_file_as!(
            NearbyRow,
            "src/infrastructure/sql/bengkel/find_nearby.sql",
            longitude, // X = lng
            latitude,  // Y = lat
            radius_meter,
            limit
        )
        .fetch_all(&self.pool)
        .await
        .map_err(db_err)?;

        Ok(rows
            .into_iter()
            .map(|r| {
                let jarak = r.jarak_meter;
                let b = Bengkel {
                    id: r.id,
                    nama: r.nama,
                    lokasi: r.lokasi,
                    latitude: r.latitude,
                    longitude: r.longitude,
                };
                (b, jarak)
            })
            .collect())
    }


}