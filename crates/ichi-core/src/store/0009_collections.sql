-- Migration 0009 (ADR-0021): user collections ("Sammlungen"), idea from the Decky plugins TabMaster and Deck Shelves
-- (no code taken). A collection is a named list of games; removing a collection or a game removes its memberships.
CREATE TABLE collection (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 60),
    position   INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL
);
CREATE UNIQUE INDEX collection_name ON collection(name COLLATE NOCASE);

CREATE TABLE collection_game (
    collection_id TEXT NOT NULL REFERENCES collection(id) ON DELETE CASCADE,
    game_id       TEXT NOT NULL REFERENCES game(id) ON DELETE CASCADE,
    added_at      TEXT NOT NULL,
    PRIMARY KEY (collection_id, game_id)
);
CREATE INDEX collection_game_game ON collection_game(game_id);
