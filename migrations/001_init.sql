CREATE TABLE sessions (
    token_hash  TEXT PRIMARY KEY,   -- SHA-256 of the cookie token, never the token itself
    expires_at  TEXT NOT NULL
);

CREATE TABLE cans (
    _id INTEGER PRIMARY KEY,
    flavor TEXT, 
    shape  TEXT,
    logo TEXT,
    origin TEXT,
    design TEXT,
    gem BOOLEAN,
    year SMALLINT
    -- dropping the '-' column with two entries
);

CREATE TABLE images  (
    _id SERIAL PRIMARY KEY,
    can INTEGER NOT NULL REFERENCES cans(_id),
    filepath TEXT UNIQUE,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL
);
