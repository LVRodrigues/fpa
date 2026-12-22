-- Keep historical counts where the individual DERs have not yet been identified.
ALTER TABLE functions
    ADD COLUMN IF NOT EXISTS der_details jsonb
    CHECK (der_details IS NULL OR (type IN ('EE', 'CE', 'SE') AND jsonb_typeof(der_details) = 'object'));
