WITH titik AS (
    SELECT ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography AS p
)
SELECT
    b.id,
    b.nama,
    b.lokasi,
    ST_Y(b.koordinat::geometry) AS "latitude!",
    ST_X(b.koordinat::geometry) AS "longitude!",
    ST_Distance(b.koordinat, t.p) AS "jarak_meter!"
FROM bengkel b, titik t
WHERE ST_DWithin(b.koordinat, t.p, $3)
ORDER BY b.koordinat <-> t.p
LIMIT $4