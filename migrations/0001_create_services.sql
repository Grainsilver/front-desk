CREATE TABLE services (
    id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    price_usd INTEGER NOT NULL CHECK (price_usd >= 0),
    duration_minutes INTEGER NOT NULL CHECK (duration_minutes > 0)
);

INSERT INTO services (name, price_usd, duration_minutes) VALUES
    ('checkup', 60, 30),
    ('cleaning', 90, 45),
    ('whitening', 250, 60);

ALTER TABLE services ENABLE ROW LEVEL SECURITY;
ALTER TABLE _sqlx_migrations ENABLE ROW LEVEL SECURITY;