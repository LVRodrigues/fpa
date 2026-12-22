-- Unknown DER counts on existing transactions remain NULL until measured.
ALTER TABLE functions
    ADD COLUMN IF NOT EXISTS der_count integer
    CHECK (der_count IS NULL OR (type IN ('EE', 'CE', 'SE') AND der_count > 0));
