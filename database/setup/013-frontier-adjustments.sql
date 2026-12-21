-- Move the project-wide settings to each existing frontier.
BEGIN;

ALTER TABLE frontiers
    ADD COLUMN IF NOT EXISTS use_adjustment_factors boolean NOT NULL DEFAULT false,
    ADD COLUMN IF NOT EXISTS use_empirical_factors boolean NOT NULL DEFAULT false;

DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM information_schema.columns
        WHERE table_schema = current_schema()
          AND table_name = 'projects'
          AND column_name = 'use_adjustment_factors'
    ) THEN
        UPDATE frontiers AS f
        SET use_adjustment_factors = p.use_adjustment_factors,
            use_empirical_factors = p.use_empirical_factors
        FROM projects AS p
        WHERE f.project = p.project AND f.tenant = p.tenant;

        ALTER TABLE projects
            DROP COLUMN use_adjustment_factors,
            DROP COLUMN use_empirical_factors;
    END IF;
END $$;

COMMIT;
