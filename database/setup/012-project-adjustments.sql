-- Project-wide opt-in settings; existing frontier factor values are retained.
ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS use_adjustment_factors boolean NOT NULL DEFAULT false,
    ADD COLUMN IF NOT EXISTS use_empirical_factors boolean NOT NULL DEFAULT false;
