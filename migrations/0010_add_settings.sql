-- A service that is no longer offered is hidden, so old visits still make sense.
ALTER TABLE services ADD COLUMN active BOOLEAN NOT NULL DEFAULT true;

-- Remember the price on the day of booking, so new prices don't rewrite the past.
ALTER TABLE appointments ADD COLUMN price_usd INTEGER;
UPDATE appointments a SET price_usd = s.price_usd FROM services s WHERE s.id = a.service_id;
ALTER TABLE appointments ALTER COLUMN price_usd SET NOT NULL;

-- Facts the clinic wants its receptionist to know, such as parking or insurance.
ALTER TABLE business ADD COLUMN facts TEXT NOT NULL DEFAULT '';
