ALTER TABLE staff
    ADD COLUMN role TEXT NOT NULL DEFAULT 'staff' CHECK (role IN ('admin', 'staff')),
    ADD COLUMN active BOOLEAN NOT NULL DEFAULT true;

-- Everyone added so far was added by the owner, from the terminal.
UPDATE staff SET role = 'admin';

CREATE TABLE leads (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations (id),
    full_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    interest TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'new' CHECK (status IN ('new', 'contacted', 'booked', 'lost')),
    notes TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- One open lead for each phone number, so the same person isn't listed twice.
CREATE UNIQUE INDEX one_open_lead ON leads (phone) WHERE status IN ('new', 'contacted');
CREATE INDEX leads_by_conversation ON leads (conversation_id);

ALTER TABLE leads ENABLE ROW LEVEL SECURITY;

-- Turn the people who already wrote in into leads.
INSERT INTO leads (conversation_id, full_name, phone, interest, status, created_at)
SELECT p.conversation_id, p.customer_name, p.phone, p.service,
       CASE WHEN p.done THEN 'booked' ELSE 'new' END, c.started_at
FROM pending_actions p JOIN conversations c ON c.id = p.conversation_id
WHERE p.kind = 'book'
ON CONFLICT DO NOTHING;

INSERT INTO leads (conversation_id, full_name, phone, interest, status, created_at)
SELECT h.conversation_id, h.customer_name, h.phone, h.reason,
       CASE WHEN h.status = 'open' THEN 'new' ELSE 'contacted' END, h.created_at
FROM handoffs h
ON CONFLICT DO NOTHING;
