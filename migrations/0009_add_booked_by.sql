-- Who booked the visit. Empty means the AI receptionist did.
ALTER TABLE appointments ADD COLUMN booked_by BIGINT REFERENCES staff (id);
