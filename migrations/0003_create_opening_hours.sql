CREATE TABLE business (
    id INTEGER PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    timezone TEXT NOT NULL
);

INSERT INTO business (timezone) VALUES ('America/New_York');

CREATE TABLE opening_hours (
    weekday INTEGER PRIMARY KEY CHECK (weekday BETWEEN 1 AND 7),
    opens TIME NOT NULL,
    closes TIME NOT NULL,
    CHECK (closes > opens)
);

-- 1 is Monday, 7 is Sunday. A day with no row is closed.
INSERT INTO opening_hours (weekday, opens, closes) VALUES
    (1, '09:00', '17:00'),
    (2, '09:00', '17:00'),
    (3, '09:00', '17:00'),
    (4, '09:00', '17:00'),
    (5, '09:00', '17:00'),
    (6, '09:00', '13:00');

ALTER TABLE business ENABLE ROW LEVEL SECURITY;
ALTER TABLE opening_hours ENABLE ROW LEVEL SECURITY;