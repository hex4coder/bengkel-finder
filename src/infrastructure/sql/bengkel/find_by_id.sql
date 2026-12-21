SELECT
    id,
    nama,
    lokasi,
    ST_Y(koordinat::geometry) AS "latitude!",
    ST_X(koordinat::geometry) AS "longitude!"
FROM bengkel
WHERE id = $1