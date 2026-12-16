ALTER TABLE perangkat ADD COLUMN sumber_labtrack jsonb;

COMMENT ON COLUMN perangkat.sumber_labtrack IS
    'Data sumber inventaris, scan, dan kendala LabTrack per perangkat, termasuk penanda metadata simulasi.';
