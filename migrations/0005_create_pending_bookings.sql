CREATE TABLE pending_bookings (
    conversation_id TEXT PRIMARY KEY REFERENCES conversations (id),
    service TEXT NOT NULL,
    customer_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    starts_at TIMESTAMPTZ NOT NULL,
    turn BIGINT NOT NULL
);

ALTER TABLE pending_bookings ENABLE ROW LEVEL SECURITY;