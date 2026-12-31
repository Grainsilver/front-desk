-- The kinds of work a customer may need a person for. The clinic can change these.
CREATE TABLE jobs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL
);

CREATE UNIQUE INDEX one_job_per_name ON jobs (lower(name));

-- Who does which job. One person can do several.
CREATE TABLE staff_jobs (
    staff_id BIGINT NOT NULL REFERENCES staff (id) ON DELETE CASCADE,
    job_id BIGINT NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
    PRIMARY KEY (staff_id, job_id)
);

CREATE INDEX staff_jobs_by_job ON staff_jobs (job_id);

ALTER TABLE staff ADD COLUMN away BOOLEAN NOT NULL DEFAULT false;

-- A request with nobody in assigned_to is waiting for an admin to decide.
ALTER TABLE handoffs
    ADD COLUMN job_id BIGINT REFERENCES jobs (id) ON DELETE SET NULL,
    ADD COLUMN assigned_to BIGINT REFERENCES staff (id) ON DELETE SET NULL,
    ADD COLUMN assigned_at TIMESTAMPTZ;

CREATE INDEX handoffs_by_person ON handoffs (assigned_to) WHERE status = 'open';

ALTER TABLE jobs ENABLE ROW LEVEL SECURITY;
ALTER TABLE staff_jobs ENABLE ROW LEVEL SECURITY;

INSERT INTO jobs (name, description) VALUES
    ('Billing', 'Charges, refunds, receipts and payment plans'),
    ('Insurance', 'What insurance covers and claims'),
    ('Dental questions', 'Questions about treatment that need a dentist');
