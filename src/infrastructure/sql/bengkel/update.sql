UPDATE bengkel
SET nama = $1,
    lokasi = $2,
    koordinat = ST_SetSRID(ST_MakePoint($3, $4), 4326)::geography
WHERE id = $5