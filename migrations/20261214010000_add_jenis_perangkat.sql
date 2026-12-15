ALTER TABLE perangkat ADD COLUMN jenis text
    CHECK (char_length(btrim(jenis)) BETWEEN 1 AND 100);
