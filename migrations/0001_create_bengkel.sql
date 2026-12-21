-- migrations/0001_create_bengkel.sql
CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE IF NOT EXISTS bengkel (
    id BIGSERIAL PRIMARY KEY,
    nama TEXT NOT NULL,
    lokasi TEXT NOT NULL,
    koordinat GEOGRAPHY(Point, 4326) NOT NULL
);

CREATE INDEX IF NOT EXISTS bengkel_koordinat_idx ON bengkel USING GIST (koordinat);