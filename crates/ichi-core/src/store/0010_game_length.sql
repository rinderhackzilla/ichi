-- Migration 0010 (ADR-0022): how long a game takes, as the user noted it from HowLongToBeat (no automatic fetch,
-- see ADR-0022). Minutes per category; `hltb_id` is the game's number on howlongtobeat.com, for the direct link.
CREATE TABLE game_length (
    game_id          TEXT PRIMARY KEY REFERENCES game(id) ON DELETE CASCADE,
    main_minutes     INTEGER CHECK (main_minutes BETWEEN 1 AND 60000),
    extra_minutes    INTEGER CHECK (extra_minutes BETWEEN 1 AND 60000),
    complete_minutes INTEGER CHECK (complete_minutes BETWEEN 1 AND 60000),
    hltb_id          INTEGER CHECK (hltb_id BETWEEN 1 AND 99999999),
    updated_at       TEXT NOT NULL
);
