CREATE TABLE lokasi (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kode text NOT NULL UNIQUE CHECK (char_length(kode) BETWEEN 2 AND 32),
    nama text NOT NULL CHECK (char_length(nama) BETWEEN 1 AND 100),
    tipe text NOT NULL CHECK (tipe IN ('lab', 'kelas')),
    aktif boolean NOT NULL DEFAULT true
);

CREATE TABLE perangkat (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kode text NOT NULL UNIQUE CHECK (char_length(kode) BETWEEN 2 AND 32),
    nama text NOT NULL CHECK (char_length(nama) BETWEEN 1 AND 100),
    lokasi_id bigint NOT NULL REFERENCES lokasi (id),
    status text NOT NULL DEFAULT 'aktif' CHECK (status IN ('aktif', 'arsip')),
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    diubah_pada timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX perangkat_lokasi_idx ON perangkat (lokasi_id, status);

CREATE TABLE kriteria (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kode text NOT NULL UNIQUE CHECK (char_length(kode) BETWEEN 2 AND 32),
    nama text NOT NULL CHECK (char_length(nama) BETWEEN 1 AND 100)
);

CREATE TABLE versi_kriteria (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    nama text NOT NULL CHECK (char_length(nama) BETWEEN 1 AND 100),
    nomor integer NOT NULL CHECK (nomor > 0),
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'aktif', 'nonaktif')),
    dibuat_oleh bigint NOT NULL REFERENCES pengguna (id),
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    diubah_pada timestamptz NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX versi_kriteria_nomor_idx ON versi_kriteria (nomor);
CREATE UNIQUE INDEX versi_kriteria_aktif_idx ON versi_kriteria ((1))
    WHERE status = 'aktif';

CREATE TABLE konfigurasi_kriteria (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    versi_id bigint NOT NULL REFERENCES versi_kriteria (id) ON DELETE CASCADE,
    kriteria_id bigint NOT NULL REFERENCES kriteria (id),
    nama_tampil text NOT NULL CHECK (char_length(nama_tampil) BETWEEN 1 AND 100),
    jenis text NOT NULL CHECK (jenis IN ('benefit', 'cost')),
    bobot numeric NOT NULL CHECK (bobot > 0),
    urutan integer NOT NULL CHECK (urutan > 0),
    UNIQUE (versi_id, kriteria_id),
    UNIQUE (versi_id, urutan)
);

CREATE TABLE skala_penilaian (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    konfigurasi_id bigint NOT NULL REFERENCES konfigurasi_kriteria (id) ON DELETE CASCADE,
    kode text NOT NULL CHECK (char_length(kode) BETWEEN 1 AND 32),
    label text NOT NULL CHECK (char_length(label) BETWEEN 1 AND 100),
    nilai_numerik numeric NOT NULL CHECK (nilai_numerik > 0),
    UNIQUE (konfigurasi_id, kode),
    UNIQUE (konfigurasi_id, id)
);

CREATE TABLE penilaian (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    perangkat_id bigint NOT NULL REFERENCES perangkat (id),
    versi_id bigint NOT NULL REFERENCES versi_kriteria (id),
    pengguna_id bigint NOT NULL REFERENCES pengguna (id),
    status text NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'final')),
    tanggal_pemeriksaan date NOT NULL DEFAULT CURRENT_DATE,
    referensi text NOT NULL DEFAULT '' CHECK (char_length(referensi) <= 200),
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    diubah_pada timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX penilaian_perangkat_idx ON penilaian (perangkat_id, status);
CREATE INDEX penilaian_versi_idx ON penilaian (versi_id, status);

CREATE TABLE nilai_penilaian (
    penilaian_id bigint NOT NULL REFERENCES penilaian (id) ON DELETE CASCADE,
    konfigurasi_id bigint NOT NULL REFERENCES konfigurasi_kriteria (id),
    skala_id bigint NOT NULL REFERENCES skala_penilaian (id),
    PRIMARY KEY (penilaian_id, konfigurasi_id),
    FOREIGN KEY (konfigurasi_id, skala_id)
        REFERENCES skala_penilaian (konfigurasi_id, id)
        DEFERRABLE INITIALLY IMMEDIATE
);

