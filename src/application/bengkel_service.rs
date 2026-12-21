use crate::domain::{bengkel::Bengkel, repository::{BengkelRepository, RepositoryError}};

pub struct BengkelService {
    repo: Box<dyn BengkelRepository>,
}

impl BengkelService {
    pub fn new(repo: Box<dyn BengkelRepository>) -> Self {
        Self { repo }
    }

    pub async fn create(
        &self,
        nama: String,
        lokasi: String,
        latitude: f64,
        longitude: f64,
    ) -> Result<Bengkel, String> {
        let mut bengkel = Bengkel::new(nama, lokasi, latitude, longitude)?;
        let id = self.repo.save(&bengkel).await.map_err(|e| format!("{e:?}"))?;
        bengkel.id = id;
        Ok(bengkel)
    }

    pub async fn get(&self, id: i64) -> Result<Option<Bengkel>, RepositoryError> {
        self.repo.find_by_id(id).await
    }

    pub async fn list(&self) -> Result<Vec<Bengkel>, RepositoryError> {
        self.repo.find_all().await
    }

    pub async fn update(
        &self,
        id: i64,
        nama: String,
        lokasi: String,
        latitude: f64,
        longitude: f64,
    ) -> Result<Bengkel, String> {
        let mut bengkel = Bengkel::new(nama, lokasi, latitude, longitude)?;
        bengkel.id = id;
        let ok = self.repo.update(id, &bengkel).await.map_err(|e| format!("{e:?}"))?;
        if ok {
            Ok(bengkel)
        } else {
            Err("bengkel tidak ditemukan".into())
        }
    }

    pub async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        self.repo.delete(id).await
    }

    pub async fn find_nearby(
        &self,
        latitude: f64,
        longitude: f64,
        radius_meter: f64,
        limit: i64,
    ) -> Result<Vec<(Bengkel, f64)>, RepositoryError> {
        self.repo.find_nearby(latitude, longitude, radius_meter, limit).await
    }
}
