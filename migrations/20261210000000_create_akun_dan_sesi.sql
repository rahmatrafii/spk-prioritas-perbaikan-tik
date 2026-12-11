CREATE TABLE pengguna (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    username text NOT NULL UNIQUE CHECK (username COLLATE "C" ~ '^[a-z0-9][a-z0-9._-]{2,63}$'),
    nama text NOT NULL CHECK (char_length(nama) BETWEEN 1 AND 100),
    kata_sandi_hash bytea NOT NULL CHECK (octet_length(kata_sandi_hash) = 48),
    peran_kode text NOT NULL REFERENCES peran (kode),
    aktif boolean NOT NULL DEFAULT true
);

CREATE INDEX pengguna_peran_idx ON pengguna (peran_kode);

CREATE TABLE sesi_pengguna (
    token_hash bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
    pengguna_id bigint NOT NULL REFERENCES pengguna (id) ON DELETE CASCADE,
    kedaluwarsa_pada timestamptz NOT NULL
);

CREATE INDEX sesi_pengguna_pengguna_idx ON sesi_pengguna (pengguna_id, kedaluwarsa_pada);
