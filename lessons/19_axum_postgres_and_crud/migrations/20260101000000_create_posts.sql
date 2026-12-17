-- The posts table: Lesson 18's capstone store, moved into a real database.
--
--   id         BIGINT GENERATED ALWAYS AS IDENTITY  -> Postgres serial primary key
--   title      TEXT NOT NULL
--   tag        TEXT NOT NULL, capped by a CHECK     -> the DB as the last line
--              of validation (Lesson 18 did this in Rust)
--   created_at TIMESTAMPTZ DEFAULT now()            -> set by the DB, not the app
--
-- Migration files are named <version>_<description>.sql; sqlx applies each
-- exactly once and records it in the _sqlx_migrations table.

CREATE TABLE posts (
    id         BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title      TEXT NOT NULL,
    tag        TEXT NOT NULL CHECK (char_length(tag) <= 20),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);