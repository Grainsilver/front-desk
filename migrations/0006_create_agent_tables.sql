DROP TABLE pending_bookings;

CREATE TABLE pending_actions (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (id),
    kind TEXT NOT NULL CHECK (kind IN ('book', 'move', 'cancel')),
    appointment_id BIGINT REFERENCES appointments (id),
    service TEXT NOT NULL,
    customer_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    starts_at TIMESTAMPTZ NOT NULL,
    turn BIGINT NOT NULL,
    done BOOLEAN NOT NULL DEFAULT false
);

CREATE TABLE tool_calls (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (id),
    name TEXT NOT NULL,
    input JSONB NOT NULL,
    result JSONB NOT NULL,
    succeeded BOOLEAN NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE TABLE handoffs (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (id),
    customer_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    reason TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'closed')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX one_open_handoff ON handoffs (conversation_id) WHERE status = 'open';

ALTER TABLE pending_actions ENABLE ROW LEVEL SECURITY;
ALTER TABLE tool_calls ENABLE ROW LEVEL SECURITY;
ALTER TABLE handoffs ENABLE ROW LEVEL SECURITY;