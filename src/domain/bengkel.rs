
#[derive(Debug, Clone)]
pub struct Bengkel {
    pub id: i64,
    pub nama: String,
    pub lokasi: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl Bengkel {
    pub fn new(nama: String, lokasi: String, latitude: f64, longitude: f64) -> Result<Self, String> {
        if nama.trim().is_empty() {
            return Err("nama bengkel tidak boleh kosong".into());
        }

        if lokasi.trim().is_empty() {
            return Err("lokasi bengkel tidak boleh kosong".into());
        }

        if !(-90.0..=90.0).contains(&latitude) {
            return Err("latitude harus di antara -90 dan 90".into());
        }
        if !(-180.0..=180.0).contains(&longitude) {
            return Err("longitude harus di antara -180 dan 180".into());
        }

        Ok(Self {
            id: 0,
            nama,
            lokasi,
            latitude,
            longitude
        })
    }
}