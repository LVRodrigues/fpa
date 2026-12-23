-- Legacy projects keep their existing application count and function values.
ALTER TABLE projects
    ADD COLUMN IF NOT EXISTS count_type varchar(20) NOT NULL DEFAULT 'application'
    CHECK (count_type IN ('application', 'development', 'enhancement'));

-- PostgreSQL propagates these columns and constraints to both inherited function tables.
ALTER TABLE functions
    ADD COLUMN IF NOT EXISTS count_action varchar(20) NOT NULL DEFAULT 'regular'
    CHECK (count_action IN ('regular', 'added', 'changed', 'deleted', 'conversion')),
    ADD COLUMN IF NOT EXISTS previous_points integer;

DO $$ BEGIN
IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conrelid = 'functions'::regclass AND conname = 'function_previous_points_check') THEN
ALTER TABLE functions ADD CONSTRAINT function_previous_points_check CHECK (
    (count_action = 'changed' AND previous_points IS NOT NULL AND (
        (type = 'ALI' AND previous_points IN (7, 10, 15)) OR
        (type = 'AIE' AND previous_points IN (5, 7, 10)) OR
        (type IN ('EE', 'CE') AND previous_points IN (3, 4, 6)) OR
        (type = 'SE' AND previous_points IN (4, 5, 7))
    )) OR (count_action <> 'changed' AND previous_points IS NULL)
);
END IF;
END $$;
