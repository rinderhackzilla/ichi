-- Migration 0008 (ADR-0016 K13, ADR-0005 Review M1): `platform_listing` and `adapter_status` accept all seven
-- platforms, like the tables since 0003. SQLite cannot change a CHECK in place, so both tables are rebuilt in one
-- migration. The runner has foreign keys off and rolls back on any new violation; IDs and rows stay unchanged, so
-- every ON DELETE RESTRICT reference (`edition`, `installation`, `session`, overlaps, account tables) stays valid.
-- Columns are listed explicitly; both tables are unchanged since 0001.

CREATE TABLE platform_listing_new (
    id                      TEXT PRIMARY KEY,
    edition_id              TEXT NOT NULL REFERENCES edition(id) ON DELETE RESTRICT,
    platform                TEXT NOT NULL
                                CHECK (platform IN ('steam', 'epic', 'gog', 'ubisoft', 'battlenet', 'ea', 'local')),
    external_id             TEXT NOT NULL,
    title_raw               TEXT NOT NULL,
    classification          TEXT NOT NULL DEFAULT 'game' CHECK (classification IN ('game', 'technical')),
    classification_override TEXT NULL CHECK (classification_override IN ('game', 'technical')),
    platform_last_played_at TEXT NULL,
    first_seen_at           TEXT NOT NULL,
    last_seen_at            TEXT NOT NULL,
    UNIQUE (platform, external_id)
);
INSERT INTO platform_listing_new (id, edition_id, platform, external_id, title_raw, classification,
    classification_override, platform_last_played_at, first_seen_at, last_seen_at)
SELECT id, edition_id, platform, external_id, title_raw, classification,
    classification_override, platform_last_played_at, first_seen_at, last_seen_at
FROM platform_listing;
DROP TABLE platform_listing;
ALTER TABLE platform_listing_new RENAME TO platform_listing;
CREATE INDEX platform_listing_edition ON platform_listing(edition_id);

CREATE TABLE adapter_status_new (
    platform        TEXT PRIMARY KEY
                        CHECK (platform IN ('steam', 'epic', 'gog', 'ubisoft', 'battlenet', 'ea', 'local')),
    state           TEXT NOT NULL CHECK (state IN ('ok', 'not_installed', 'error')),
    error_code      TEXT NULL,
    last_success_at TEXT NULL,
    updated_at      TEXT NOT NULL
);
INSERT INTO adapter_status_new (platform, state, error_code, last_success_at, updated_at)
SELECT platform, state, error_code, last_success_at, updated_at FROM adapter_status;
DROP TABLE adapter_status;
ALTER TABLE adapter_status_new RENAME TO adapter_status;
