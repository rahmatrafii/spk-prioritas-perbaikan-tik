CREATE TABLE peran (
    kode text PRIMARY KEY,
    nama text NOT NULL UNIQUE
);

INSERT INTO peran (kode, nama) VALUES
    ('admin', 'Admin'),
    ('penilai', 'Penilai'),
    ('pimpinan', 'Pimpinan');
