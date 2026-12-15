-- Migration 0002 (T2a, ADR-0004/0005/0007): ICHI play sessions. Never hard-delete: foreign keys ON DELETE RESTRICT.
-- Timestamps are ISO-8601 UTC text as in 0001. Not in 0002: `setting`, `artwork`.
CREATE TABLE session (
    id                 TEXT PRIMARY KEY,
    game_id            TEXT NOT NULL REFERENCES game(id) ON DELETE RESTRICT,
    installation_id    TEXT NOT NULL REFERENCES installation(id) ON DELETE RESTRICT,
    started_at         TEXT NOT NULL,
    ended_at           TEXT NULL,
    last_seen_at       TEXT NOT NULL,
    origin             TEXT NOT NULL CHECK (origin IN ('ichi_launch', 'detected')),
    end_reason         TEXT NULL CHECK (end_reason IN ('process_exit', 'ichi_closed', 'recovered_crash')),
    -- The process whose detection opened the session; set once, never changed (ADR-0007; `launching` is memory-only).
    pid                INTEGER NOT NULL,
    process_start_time TEXT NOT NULL,
    CHECK ((ended_at IS NULL) = (end_reason IS NULL))
);
-- Playtime and "last played" per game.
CREATE INDEX session_game_started ON session(game_id, started_at);
-- Open sessions only: recovery at start and the per-game busy check.
CREATE INDEX session_open ON session(game_id) WHERE ended_at IS NULL;
