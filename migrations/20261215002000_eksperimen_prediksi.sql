CREATE TABLE pelatihan (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    dataset_id bigint NOT NULL REFERENCES dataset_ml(id),
    seed bigint NOT NULL CHECK (seed >= 0),
    dibuat_pada timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE eksperimen_ml (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    pelatihan_id bigint NOT NULL REFERENCES pelatihan(id),
    model text NOT NULL CHECK (model IN ('Decision Tree','Backpropagation')),
    split integer NOT NULL CHECK (split IN (70,80)),
    evaluasi jsonb NOT NULL,
    artefak jsonb NOT NULL,
    UNIQUE (pelatihan_id,model,split)
);

CREATE TABLE model_klasifikasi (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    eksperimen_id bigint NOT NULL REFERENCES eksperimen_ml(id),
    alasan text NOT NULL CHECK (length(btrim(alasan)) BETWEEN 1 AND 500),
    pembuat_id bigint NOT NULL REFERENCES pengguna(id),
    dibuat_pada timestamptz NOT NULL DEFAULT now(),
    aktif boolean NOT NULL DEFAULT true
);
CREATE UNIQUE INDEX satu_model_aktif ON model_klasifikasi(aktif) WHERE aktif;

CREATE TABLE pembanding_narasumber (
    dataset_id bigint NOT NULL REFERENCES dataset_ml(id),
    hasil_id bigint NOT NULL REFERENCES hasil_wp(id),
    kategori text NOT NULL CHECK (length(btrim(kategori)) BETWEEN 1 AND 60),
    referensi text NOT NULL CHECK (length(btrim(referensi)) BETWEEN 1 AND 200),
    catatan text NOT NULL CHECK (length(catatan) <= 500),
    dicatat_oleh bigint NOT NULL REFERENCES pengguna(id),
    dicatat_pada timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (dataset_id,hasil_id)
);
