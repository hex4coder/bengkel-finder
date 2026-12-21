```markdown
# bengkel-finder

Backend untuk mencari bengkel terdekat dari posisi pengendara. Dibangun dengan Rust, Axum, SQLx, dan PostgreSQL + PostGIS, dengan arsitektur Clean Architecture.

## Fitur

- CRUD data bengkel (nama, lokasi, koordinat)
- Pencarian bengkel terdekat berdasarkan koordinat pengendara, dengan radius dan batas jumlah hasil
- Migrasi database otomatis saat server dijalankan
- Query SQL disimpan di file `.sql` dan divalidasi saat kompilasi

## Teknologi

| Kebutuhan       | Library / Tool                     |
| --------------- | ---------------------------------- |
| Web framework   | Axum 0.7                           |
| Database        | PostgreSQL 16 + PostGIS 3.4        |
| Akses database  | SQLx 0.8                           |
| Async runtime   | Tokio                              |
| Serialisasi     | Serde                              |
| Environment     | dotenvy                            |
| Error handling  | anyhow                             |

## Prasyarat

- [Rust](https://rustup.rs/) (edisi 2021 ke atas)
- [Docker](https://www.docker.com/) dan Docker Compose

## Struktur Folder

```

bengkel-finder/
├── Cargo.toml
├── .env                           # DATABASE_URL (jangan di-commit)
├── .gitignore
├── docker-compose.yml             # PostgreSQL + PostGIS
├── api.http                       # Contoh request untuk REST Client (VS Code)
├── migrations/                    # File SQL migrasi, dijalankan berurutan
│   └── 0001_create_bengkel.sql
│
└── src/
    ├── main.rs                    # Composition root: merakit semua layer
    │
    ├── domain/                    # Entitas dan kontrak, tanpa dependensi framework
    │   ├── mod.rs
    │   ├── bengkel.rs             # struct Bengkel + validasi
    │   └── repository.rs          # trait BengkelRepository + RepositoryError
    │
    ├── application/               # Use cases
    │   ├── mod.rs
    │   └── bengkel_service.rs     # create, get, list, update, delete, find_nearby
    │
    ├── infrastructure/            # Adapter database
    │   ├── mod.rs
    │   ├── database.rs            # koneksi pool dan menjalankan migrasi
    │   ├── postgres_bengkel_repository.rs
    │   └── sql/
    │       └── bengkel/
    │           ├── find_all.sql
    │           ├── find_by_id.sql
    │           ├── insert.sql
    │           ├── update.sql
    │           ├── delete.sql
    │           └── find_nearby.sql
    │
    └── http/                      # Adapter HTTP (Axum)
        ├── mod.rs
        ├── state.rs               # AppState: kumpulan service untuk router
        ├── routes.rs              # Pendaftaran endpoint
        ├── handlers.rs            # Handler: parsing request, panggil service
        ├── dto.rs                 # Bentuk request dan response JSON
        └── error.rs               # Mapping error ke HTTP status code

```

### Alur dependensi

```
http  ──►  application  ──►  domain  ◄──  infrastructure
                                 ▲
                main.rs (merakit semuanya)
```

Domain tidak bergantung pada framework apa pun. Infrastructure bergantung pada domain karena mengimplementasikan trait-nya.

## Menjalankan Project

### 1. Jalankan database

```bash
docker compose up -d
```

Pastikan PostGIS aktif:

```bash
docker compose exec db psql -U bengkel -d bengkel_db -c "SELECT PostGIS_Version();"
```

### 2. Siapkan environment

Buat file `.env` di root project:

```env
DATABASE_URL=postgres://bengkel:bengkel123@localhost:5432/bengkel_db
```

### 3. Jalankan server

```bash
cargo run
```

Migrasi dijalankan otomatis saat server start. Server berjalan di `http://localhost:3000`.

> Catatan: karena SQLx memeriksa query saat kompilasi, pastikan database sudah berjalan sebelum `cargo build` atau `cargo run`.

### Build tanpa database (opsional)

Untuk CI atau build tanpa koneksi database, jalankan `cargo sqlx prepare` sekali saat database aktif (membutuhkan `sqlx-cli`). Setelah folder `.sqlx/` dibuat, build bisa memakai:

```bash
SQLX_OFFLINE=true cargo build
```

## Endpoint API

Base URL: `http://localhost:3000`

| Method | Endpoint                | Deskripsi                              |
| ------ | ----------------------- | -------------------------------------- |
| POST   | `/bengkel`              | Tambah bengkel baru                    |
| GET    | `/bengkel`              | Ambil semua bengkel                    |
| GET    | `/bengkel/nearby`       | Cari bengkel terdekat dari koordinat   |
| GET    | `/bengkel/:id`          | Ambil satu bengkel berdasarkan id      |
| PUT    | `/bengkel/:id`          | Ubah data bengkel                      |
| DELETE | `/bengkel/:id`          | Hapus bengkel                          |

### POST `/bengkel`

Request body:

```json
{
  "nama": "Bengkel Maju Jaya",
  "lokasi": "Jl. Sultan Hasanuddin, Makassar",
  "latitude": -5.1477,
  "longitude": 119.4327
}
```

Response `201 Created`:

```json
{
  "id": 1,
  "nama": "Bengkel Maju Jaya",
  "lokasi": "Jl. Sultan Hasanuddin, Makassar",
  "latitude": -5.1477,
  "longitude": 119.4327
}
```

### GET `/bengkel`

Response `200 OK`:

```json
[
  {
    "id": 1,
    "nama": "Bengkel Maju Jaya",
    "lokasi": "Jl. Sultan Hasanuddin, Makassar",
    "latitude": -5.1477,
    "longitude": 119.4327
  }
]
```

### GET `/bengkel/nearby`

Query parameter:

| Parameter   | Tipe   | Wajib | Default | Keterangan                          |
| ----------- | ------ | ----- | ------- | ----------------------------------- |
| `latitude`  | float  | ya    | -       | Lintang posisi pengendara           |
| `longitude` | float  | ya    | -       | Bujur posisi pengendara             |
| `radius`    | float  | tidak | 5000    | Radius pencarian dalam meter        |
| `limit`     | integer| tidak | 10      | Jumlah maksimal hasil               |

Contoh:

```
GET /bengkel/nearby?latitude=-5.1477&longitude=119.4327&radius=5000&limit=10
```

Response `200 OK`, diurutkan dari yang terdekat:

```json
[
  {
    "id": 1,
    "nama": "Bengkel Maju Jaya",
    "lokasi": "Jl. Sultan Hasanuddin, Makassar",
    "latitude": -5.1477,
    "longitude": 119.4327,
    "jarak_meter": 0.0
  }
]
```

### GET `/bengkel/:id`

Response `200 OK` berisi satu objek bengkel (format sama seperti POST). Jika id tidak ada, response `404 Not Found`.

### PUT `/bengkel/:id`

Request body sama dengan POST. Response `200 OK` berisi data bengkel yang sudah diubah. Jika id tidak ada, response `400 Bad Request` dengan pesan `bengkel tidak ditemukan`.

### DELETE `/bengkel/:id`

Response `204 No Content` jika berhasil. Jika id tidak ada, response `404 Not Found`.

## Format Error

Semua error dikembalikan dalam format JSON:

```json
{
  "error": "nama bengkel tidak boleh kosong"
}
```

| Status | Penyebab                                              |
| ------ | ----------------------------------------------------- |
| 400    | Validasi gagal (nama/lokasi kosong, koordinat di luar rentang) |
| 404    | Data tidak ditemukan                                  |
| 500    | Kesalahan database                                    |

## Validasi Input

- `nama` dan `lokasi` tidak boleh kosong.
- `latitude` harus di antara -90 dan 90.
- `longitude` harus di antara -180 dan 180.

## Pengujian dengan REST Client

File `api.http` di root project berisi contoh request untuk setiap endpoint. Di VS Code, install ekstensi **REST Client**, lalu klik **Send Request** di atas setiap blok.

## Roadmap

- [ ] Autentikasi user (registrasi, login, JWT)
- [ ] Proteksi route yang mengubah data
- [ ] Logging dengan `tracing`
- [ ] Integrasi layanan routing (OSRM) untuk jarak tempuh di jalan
- [ ] Seeding data bengkel awal

## Lisensi

Belum ditentukan.
```