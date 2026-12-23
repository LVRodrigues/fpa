-- Each existing frontier receives its original counting scope, without changing record IDs.
BEGIN;
CREATE TABLE IF NOT EXISTS frontier_counts (
    count_id uuid PRIMARY KEY,
    frontier uuid NOT NULL REFERENCES frontiers(frontier) ON DELETE CASCADE,
    tenant uuid NOT NULL REFERENCES tenants(tenant),
    source_count uuid REFERENCES frontier_counts(count_id) ON DELETE SET NULL,
    name varchar(255) NOT NULL,
    stage varchar(255) NOT NULL DEFAULT '',
    count_type varchar(20) NOT NULL CHECK (count_type IN ('application','development','enhancement')),
    created_at timestamptz NOT NULL DEFAULT CURRENT_TIMESTAMP,
    use_adjustment_factors boolean NOT NULL DEFAULT false,
    use_empirical_factors boolean NOT NULL DEFAULT false,
    closed_at timestamptz,
    frozen_functions jsonb,
    result jsonb,
    UNIQUE (count_id, frontier, tenant),
    CHECK ((closed_at IS NULL AND frozen_functions IS NULL AND result IS NULL) OR (closed_at IS NOT NULL AND frozen_functions IS NOT NULL AND jsonb_typeof(frozen_functions) = 'array' AND result IS NOT NULL AND jsonb_typeof(result) = 'object'))
);
CREATE INDEX IF NOT EXISTS ix_frontier_counts_frontier ON frontier_counts(frontier, created_at DESC);
INSERT INTO frontier_counts (count_id, frontier, tenant, name, stage, count_type, created_at, use_adjustment_factors, use_empirical_factors)
SELECT f.frontier, f.frontier, f.tenant, 'Initial count', '', p.count_type, p.time, f.use_adjustment_factors, f.use_empirical_factors
FROM frontiers f JOIN projects p ON p.project = f.project
ON CONFLICT (count_id) DO NOTHING;

ALTER TABLE functions ADD COLUMN IF NOT EXISTS count_id uuid;
UPDATE functions SET count_id = frontier WHERE count_id IS NULL;
ALTER TABLE functions ALTER COLUMN count_id SET NOT NULL;
ALTER TABLE functions ADD CONSTRAINT fk_functions_count FOREIGN KEY (count_id, frontier, tenant) REFERENCES frontier_counts(count_id, frontier, tenant);
ALTER TABLE functions_datas ADD CONSTRAINT fk_functions_datas_count FOREIGN KEY (count_id, frontier, tenant) REFERENCES frontier_counts(count_id, frontier, tenant);
ALTER TABLE functions_transactions ADD CONSTRAINT fk_functions_transactions_count FOREIGN KEY (count_id, frontier, tenant) REFERENCES frontier_counts(count_id, frontier, tenant);
CREATE INDEX ix_functions_datas_count ON functions_datas(count_id);
CREATE INDEX ix_functions_transactions_count ON functions_transactions(count_id);

ALTER TABLE factors ADD COLUMN IF NOT EXISTS count_id uuid;
UPDATE factors SET count_id = frontier WHERE count_id IS NULL;
ALTER TABLE factors ALTER COLUMN count_id SET NOT NULL;
ALTER TABLE factors DROP CONSTRAINT pk_factors;
ALTER TABLE factors ADD CONSTRAINT pk_factors PRIMARY KEY (count_id, factor);
ALTER TABLE factors ADD CONSTRAINT fk_factors_count FOREIGN KEY (count_id, frontier, tenant) REFERENCES frontier_counts(count_id, frontier, tenant) ON DELETE CASCADE;
ALTER TABLE empiricals ADD COLUMN IF NOT EXISTS count_id uuid;
UPDATE empiricals SET count_id = frontier WHERE count_id IS NULL;
ALTER TABLE empiricals ALTER COLUMN count_id SET NOT NULL;
ALTER TABLE empiricals DROP CONSTRAINT pk_empiricals;
ALTER TABLE empiricals ADD CONSTRAINT pk_empiricals PRIMARY KEY (count_id, empirical);
ALTER TABLE empiricals ADD CONSTRAINT fk_empiricals_count FOREIGN KEY (count_id, frontier, tenant) REFERENCES frontier_counts(count_id, frontier, tenant) ON DELETE CASCADE;

GRANT SELECT, INSERT, UPDATE, DELETE ON frontier_counts TO "fpa-access";
ALTER TABLE frontier_counts ENABLE ROW LEVEL SECURITY;
CREATE POLICY frontier_counts_policy ON frontier_counts USING (tenant = current_setting('app.current_tenant')::uuid);
COMMIT;
