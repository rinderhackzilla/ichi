-- Migration 0006 (ADR-0010, ADR-0014): artwork with manual/automatic invariant, SteamGridDB link and provider status.
-- Additive only. Timestamps are ISO-8601 UTC text as in 0001.
CREATE TABLE IF NOT EXISTS artwork (
    id                 TEXT PRIMARY KEY,
    game_id            TEXT NOT NULL REFERENCES game(id) ON DELETE RESTRICT,
    kind               TEXT NOT NULL CHECK (kind IN ('cover', 'hero', 'logo', 'icon')),
    source             TEXT NOT NULL
                       CHECK (source IN ('user_file', 'steamgriddb', 'steam_librarycache', 'steamgriddb_auto')),
    -- 1 = manual choice; derived from the source (ADR-0010).
    is_override        INTEGER NOT NULL CHECK (is_override = (source IN ('user_file', 'steamgriddb'))),
    -- Relative to app_data_dir\artwork (manual) or app_cache_dir\artwork (automatic); `w300` lies next to it.
    file_path          TEXT NOT NULL,
    width              INTEGER NOT NULL,
    height             INTEGER NOT NULL,
    dominant_color     TEXT NOT NULL,
    has_alpha          INTEGER NOT NULL CHECK (has_alpha IN (0, 1)),
    created_at         TEXT NOT NULL,
    -- SteamGridDB (ADR-0014); the remote URL is internal only and never leaves the core.
    remote_asset_id    TEXT NULL,
    remote_game_id     TEXT NULL,
    author_name        TEXT NULL,
    remote_url         TEXT NULL,
    -- Automatic sources: identity of the source file (relative name, size, mtime) to skip unchanged imports.
    source_fingerprint TEXT NULL
);
-- Exactly one active manual choice per game and kind.
CREATE UNIQUE INDEX IF NOT EXISTS ux_artwork_manual ON artwork(game_id, kind) WHERE is_override = 1;
-- One record per automatic source, game and kind.
CREATE UNIQUE INDEX IF NOT EXISTS ux_artwork_auto ON artwork(game_id, kind, source) WHERE is_override = 0;

CREATE TABLE IF NOT EXISTS provider_game_link (
    game_id        TEXT PRIMARY KEY REFERENCES game(id) ON DELETE RESTRICT,
    provider       TEXT NOT NULL CHECK (provider IN ('steamgriddb')),
    remote_game_id TEXT NOT NULL,
    link_source    TEXT NOT NULL CHECK (link_source IN ('user', 'auto')),
    matched_by     TEXT NOT NULL CHECK (matched_by IN ('platform_id', 'title')),
    updated_at     TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS provider_status (
    provider   TEXT PRIMARY KEY CHECK (provider IN ('steamgriddb')),
    state      TEXT NOT NULL
               CHECK (state IN ('disabled', 'no_key', 'unchecked', 'ok', 'invalid_key', 'offline', 'rate_limited', 'error')),
    error_code TEXT NULL,
    updated_at TEXT NOT NULL,
    CHECK ((state = 'error') = (error_code IS NOT NULL))
);
