-- One immutable application snapshot for each finalized delivery.
BEGIN;
ALTER TABLE frontier_counts ADD COLUMN IF NOT EXISTS generated_application boolean NOT NULL DEFAULT false;
CREATE UNIQUE INDEX IF NOT EXISTS ux_frontier_counts_generated_application
    ON frontier_counts(source_count) WHERE generated_application;
ALTER TABLE frontier_counts ADD CONSTRAINT ck_generated_application
    CHECK (NOT generated_application OR (count_type = 'application'));
COMMIT;
