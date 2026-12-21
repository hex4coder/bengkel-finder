INSERT INTO bengkel (nama, lokasi, koordinat)
VALUES ($1, $2, ST_SetSRID(ST_MakePoint($3, $4), 4326)::geography)
RETURNING id