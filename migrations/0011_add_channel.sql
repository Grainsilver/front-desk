-- How the customer reached us: typing on the website, or talking.
ALTER TABLE conversations
    ADD COLUMN channel TEXT NOT NULL DEFAULT 'chat' CHECK (channel IN ('chat', 'voice'));
