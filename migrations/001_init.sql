CREATE TABLE sessions (
    token_hash  TEXT PRIMARY KEY,   -- SHA-256 of the cookie token, never the token itself
    expires_at  TEXT NOT NULL
);
