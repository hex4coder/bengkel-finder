use async_trait::async_trait;

use crate::domain::bengkel::Bengkel;

#[derive(Debug)]
pub enum RepositoryError {
    Database(String)
}

impl From<sqlx::Error> for RepositoryError {
    fn from(value: sqlx::Error) -> Self {
        RepositoryError::Database(format!("{value:?}"))
    }
}

#[async_trait]
pub trait BengkelRepository: Send + Sync {
    async fn find_all(&self) -> Result<Vec<Bengkel>, RepositoryError>;
    async fn find_by_id(&self, id: i64) -> Result<Option<Bengkel>, RepositoryError>;
    async fn save(&self, bengkel: &Bengkel) -> Result<i64, RepositoryError>;
    async fn update(&self, bengkel: &Bengkel) -> Result<bool, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
    async fn find_nearby(
        &self,
        latitude: f64,
        longitude: f64,
        radius_meter: f64,
        limit: i64
    ) -> Result<Vec<(Bengkel, f64)>, RepositoryError>; // kembalikan jarak dan bengkel
}