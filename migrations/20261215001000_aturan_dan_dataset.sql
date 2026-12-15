CREATE TABLE aturan_label (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    versi_id bigint NOT NULL REFERENCES versi_kriteria(id),
    metode text NOT NULL DEFAULT 'ambang_s' CHECK (metode = 'ambang_s'),
    batas text NOT NULL CHECK (length(btrim(batas)) BETWEEN 1 AND 4000),
    dasar text NOT NULL CHECK (length(btrim(dasar)) BETWEEN 1 AND 500),
    pembuat_id bigint NOT NULL REFERENCES pengguna(id),
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    UNIQUE (versi_id,id)
);

ALTER TABLE proses_wp ADD COLUMN aturan_id bigint,
    ADD FOREIGN KEY (versi_id,aturan_id) REFERENCES aturan_label(versi_id,id);

CREATE TABLE label_hasil_wp (
    hasil_id bigint NOT NULL REFERENCES hasil_wp(id),
    aturan_id bigint NOT NULL REFERENCES aturan_label(id),
    kategori text NOT NULL CHECK (length(btrim(kategori)) BETWEEN 1 AND 60),
    PRIMARY KEY (hasil_id,aturan_id)
);

CREATE TABLE dataset_ml (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    proses_id bigint NOT NULL REFERENCES proses_wp(id),
    aturan_id bigint NOT NULL REFERENCES aturan_label(id),
    pembuat_id bigint NOT NULL REFERENCES pengguna(id),
    diterbitkan_pada timestamptz NOT NULL DEFAULT now(),
    isi jsonb NOT NULL,
    UNIQUE (proses_id,aturan_id)
);
