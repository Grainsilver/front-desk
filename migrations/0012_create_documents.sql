-- pgvector lets Postgres compare meanings, not just words.
CREATE SCHEMA IF NOT EXISTS extensions;
CREATE EXTENSION IF NOT EXISTS vector WITH SCHEMA extensions;

CREATE TABLE documents (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title TEXT NOT NULL,
    pages TEXT[] NOT NULL,
    -- checking: we are reading it. ready: a person must decide. approved: the AI may use it.
    status TEXT NOT NULL DEFAULT 'checking' CHECK (status IN ('checking', 'ready', 'approved')),
    ai_checked BOOLEAN NOT NULL DEFAULT false,
    uploaded_by BIGINT NOT NULL REFERENCES staff (id),
    approved_by BIGINT REFERENCES staff (id),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    approved_at TIMESTAMPTZ
);

CREATE TABLE document_flags (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    document_id BIGINT NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    severity TEXT NOT NULL CHECK (severity IN ('high', 'medium', 'low')),
    category TEXT NOT NULL,
    page INTEGER NOT NULL,
    quote TEXT NOT NULL,
    problem TEXT NOT NULL,
    suggestion TEXT NOT NULL,
    found_by_ai BOOLEAN NOT NULL
);

-- Small passages of approved documents, each with its meaning as 768 numbers.
CREATE TABLE document_passages (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    document_id BIGINT NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    page INTEGER NOT NULL,
    body TEXT NOT NULL,
    meaning extensions.vector(768) NOT NULL
);

CREATE INDEX document_flags_by_document ON document_flags (document_id);
CREATE INDEX document_passages_by_document ON document_passages (document_id);

ALTER TABLE documents ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_flags ENABLE ROW LEVEL SECURITY;
ALTER TABLE document_passages ENABLE ROW LEVEL SECURITY;
