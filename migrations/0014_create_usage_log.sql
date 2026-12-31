-- Counts chat messages and calls, so strangers can't use up the clinic's AI.
-- "visitor" is a scrambled address, never the real one. Rows are deleted after a day.
CREATE TABLE usage_log (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('chat', 'call')),
    visitor TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX usage_log_by_time ON usage_log (kind, created_at);

ALTER TABLE usage_log ENABLE ROW LEVEL SECURITY;

-- A check that never finished is noticed by its age.
ALTER TABLE documents ADD COLUMN check_started_at TIMESTAMPTZ NOT NULL DEFAULT now();
