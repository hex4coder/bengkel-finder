use serde::{Deserialize, Serialize};

use crate::domain::bengkel::Bengkel;



#[derive(Deserialize)]
pub struct BengkelRequest {
    pub id: i64,
    pub nama: String,
    pub lokasi: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Serialize)]
pub struct BengkelResponse {
    pub id: i64,
    pub nama: String,
    pub lokasi: String,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Serialize)]
pub struct BengkelNearbyResponse {
    #[serde(flatten)]
    pub bengkel: BengkelResponse,
    pub jarak_meter: f64,
}

#[derive(Deserialize)]
pub struct NearbyQuery {
    pub latitude: f64,
    pub longitude: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default = "default_limit")]
    pub limit: i64,
}

fn default_radius() -> f64 {
    5000.0
}

fn default_limit() -> i64 {
    10
}

impl From<Bengkel> for BengkelResponse {
    fn from(b: Bengkel) -> Self {
        Self {
            id: b.id,
            nama: b.nama,
            lokasi: b.lokasi,
            latitude: b.latitude,
            longitude: b.longitude,
        }
    }
}