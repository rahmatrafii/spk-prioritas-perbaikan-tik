ALTER TABLE perangkat ADD COLUMN catatan_kondisi text
    CHECK (char_length(btrim(catatan_kondisi)) BETWEEN 1 AND 300);
