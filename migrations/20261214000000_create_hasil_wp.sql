CREATE TABLE proses_wp (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    versi_id bigint NOT NULL REFERENCES versi_kriteria (id),
    versi_nomor integer NOT NULL CHECK (versi_nomor > 0),
    versi_nama text NOT NULL,
    pelaksana_id bigint NOT NULL REFERENCES pengguna (id),
    pelaksana_nama text NOT NULL,
    dihitung_pada timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE kriteria_proses_wp (
    proses_id bigint NOT NULL REFERENCES proses_wp (id),
    konfigurasi_id bigint NOT NULL REFERENCES konfigurasi_kriteria (id),
    kriteria_id bigint NOT NULL REFERENCES kriteria (id),
    kode text NOT NULL,
    nama text NOT NULL,
    jenis text NOT NULL CHECK (jenis IN ('benefit', 'cost')),
    urutan integer NOT NULL CHECK (urutan > 0),
    bobot numeric NOT NULL CHECK (bobot > 0 AND bobot < 'Infinity'::numeric),
    bobot_normal double precision NOT NULL CHECK (bobot_normal > 0 AND bobot_normal <= 1),
    PRIMARY KEY (proses_id, konfigurasi_id),
    UNIQUE (proses_id, urutan),
    UNIQUE (proses_id, kriteria_id)
);

CREATE TABLE hasil_wp (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    proses_id bigint NOT NULL REFERENCES proses_wp (id),
    penilaian_id bigint NOT NULL REFERENCES penilaian (id),
    perangkat_id bigint NOT NULL REFERENCES perangkat (id),
    perangkat_kode text NOT NULL,
    perangkat_nama text NOT NULL,
    tanggal_pemeriksaan date NOT NULL,
    s double precision NOT NULL CHECK (s > 0 AND s < 'Infinity'::double precision),
    v double precision NOT NULL CHECK (v > 0 AND v <= 1),
    peringkat integer NOT NULL CHECK (peringkat > 0),
    kategori text CHECK (char_length(btrim(kategori)) > 0),
    UNIQUE (proses_id, penilaian_id),
    UNIQUE (proses_id, perangkat_id),
    UNIQUE (proses_id, id)
);

CREATE TABLE nilai_hasil_wp (
    proses_id bigint NOT NULL,
    hasil_id bigint NOT NULL,
    konfigurasi_id bigint NOT NULL,
    skala_id bigint NOT NULL,
    skala_kode text NOT NULL,
    skala_label text NOT NULL,
    nilai numeric NOT NULL CHECK (nilai > 0 AND nilai < 'Infinity'::numeric),
    PRIMARY KEY (proses_id, hasil_id, konfigurasi_id),
    FOREIGN KEY (proses_id, hasil_id) REFERENCES hasil_wp (proses_id, id),
    FOREIGN KEY (proses_id, konfigurasi_id) REFERENCES kriteria_proses_wp (proses_id, konfigurasi_id),
    FOREIGN KEY (konfigurasi_id, skala_id) REFERENCES skala_penilaian (konfigurasi_id, id)
);
