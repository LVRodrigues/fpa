-- Retain the source-function identity across copied counts and preserve any corrected final result for audit.
BEGIN;
ALTER TABLE functions ADD COLUMN IF NOT EXISTS baseline_function_id uuid;
ALTER TABLE frontier_counts ADD COLUMN IF NOT EXISTS original_frozen_functions jsonb,
    ADD COLUMN IF NOT EXISTS original_result jsonb,
    ADD COLUMN IF NOT EXISTS reconciled_at timestamptz;

-- Older copies did not record an identity. Only infer unambiguous type/name matches.
WITH candidates AS (
    SELECT f.function, f.count_id, (entry.value->>'id')::uuid AS baseline_id,
           count(*) OVER (PARTITION BY f.function, f.count_id) AS matches,
           count(*) OVER (PARTITION BY f.count_id, entry.value->>'id') AS copies
    FROM functions f
    JOIN frontier_counts c ON c.count_id=f.count_id
    JOIN frontier_counts s ON s.count_id=c.source_count AND s.frontier=c.frontier AND s.tenant=c.tenant
    CROSS JOIN LATERAL jsonb_array_elements(s.frozen_functions) item
    CROSS JOIN LATERAL jsonb_each(item) entry
    WHERE f.baseline_function_id IS NULL AND entry.key=f.type::text AND entry.value->>'name'=f.name
      AND COALESCE(entry.value->>'count_action','regular') NOT IN ('deleted','conversion')
)
UPDATE functions f SET baseline_function_id=candidate.baseline_id
FROM candidates candidate WHERE candidate.function=f.function AND candidate.count_id=f.count_id AND candidate.matches=1 AND candidate.copies=1;
COMMIT;
