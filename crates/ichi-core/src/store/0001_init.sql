-- Migration 0001 (T1, ADR-0004/0005). Never hard-delete: all foreign keys ON DELETE RESTRICT.
CREATE TABLE game (
    id            TEXT PRIMARY KEY,
    display_title TEXT NOT NULL,
    sort_title    TEXT NOT NULL,
    favorite      INTEGER NOT NULL DEFAULT 0 CHECK (favorite IN (0, 1)),
    hidden        INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    added_at      TEXT NOT NULL
);

CREATE TABLE edition (
    id         TEXT PRIMARY KEY,
    game_id    TEXT NOT NULL REFERENCES game(id) ON DELETE RESTRICT,
    name       TEXT NOT NULL,
    is_default INTEGER NOT NULL CHECK (is_default IN (0, 1))
);
CREATE INDEX edition_game ON edition(game_id);

CREATE TABLE platform_listing (
    id                      TEXT PRIMARY KEY,
    edition_id              TEXT NOT NULL REFERENCES edition(id) ON DELETE RESTRICT,
    platform                TEXT NOT NULL CHECK (platform IN ('steam', 'epic', 'local')),
    external_id             TEXT NOT NULL,
    title_raw               TEXT NOT NULL,
    classification          TEXT NOT NULL DEFAULT 'game' CHECK (classification IN ('game', 'technical')),
    classification_override TEXT NULL CHECK (classification_override IN ('game', 'technical')),
    platform_last_played_at TEXT NULL,
    first_seen_at           TEXT NOT NULL,
    last_seen_at            TEXT NOT NULL,
    UNIQUE (platform, external_id)
);
CREATE INDEX platform_listing_edition ON platform_listing(edition_id);

CREATE TABLE installation (
    id               TEXT PRIMARY KEY,
    listing_id       TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    install_path     TEXT NOT NULL,
    launch_exe       TEXT NULL,
    launch_args      TEXT NULL,
    state            TEXT NOT NULL CHECK (state IN ('installed', 'missing', 'removed')),
    last_verified_at TEXT NOT NULL
);
CREATE INDEX installation_listing ON installation(listing_id);

CREATE TABLE adapter_status (
    platform        TEXT PRIMARY KEY CHECK (platform IN ('steam', 'epic', 'local')),
    state           TEXT NOT NULL CHECK (state IN ('ok', 'not_installed', 'error')),
    error_code      TEXT NULL,
    last_success_at TEXT NULL,
    updated_at      TEXT NOT NULL
);
