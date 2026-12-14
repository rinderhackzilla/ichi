-- ADR-0015 stage 0. Credentials stay in the OS vault, outside SQLite and its backups.

CREATE TABLE account_link (
    platform      TEXT PRIMARY KEY NOT NULL
                  CHECK (platform IN ('steam', 'epic', 'gog', 'ubisoft', 'battlenet', 'ea')),
    account_enabled INTEGER NOT NULL DEFAULT 0 CHECK (account_enabled IN (0, 1)),
    auth_kind     TEXT NULL CHECK (auth_kind IN ('api_key', 'open_id', 'oauth_own_client', 'web_session')),
    -- Local display only; never logged (ADR-0012).
    account_label TEXT NULL,
    connected_at  TEXT NULL,
    disconnected_at TEXT NULL,
    last_sync_at  TEXT NULL,
    last_error_code TEXT NULL,
    CHECK ((auth_kind IS NULL AND account_enabled = 0 AND account_label IS NULL)
           OR (auth_kind IS NOT NULL AND connected_at IS NOT NULL AND disconnected_at IS NULL))
);

-- Ownership from the account; written only by `reconcile_account`, never by a scan. `gone` never deletes.
CREATE TABLE account_entitlement (
    listing_id      TEXT PRIMARY KEY NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    state           TEXT NOT NULL CHECK (state IN ('owned', 'gone')),
    first_synced_at TEXT NOT NULL,
    last_synced_at  TEXT NOT NULL
);

-- Platform playtime per source; both sources may exist, `account` wins (ADR-0015). Never added to sessions.
CREATE TABLE platform_playtime (
    listing_id     TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    source         TEXT NOT NULL CHECK (source IN ('local_file', 'account')),
    minutes        INTEGER NOT NULL CHECK (minutes >= 0),
    last_played_at TEXT NULL,
    synced_at      TEXT NOT NULL,
    PRIMARY KEY (listing_id, source)
);

-- Achievement definitions and unlock state per listing. `icon_ref` is a core cache reference, never a remote URL.
CREATE TABLE achievement (
    listing_id  TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    key         TEXT NOT NULL,
    name        TEXT NOT NULL,
    description TEXT NULL,
    icon_ref    TEXT NULL,
    hidden      INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
    unlocked_at TEXT NULL,
    rarity      REAL NULL CHECK (rarity IS NULL OR (rarity >= 0 AND rarity <= 100)),
    synced_at   TEXT NOT NULL,
    PRIMARY KEY (listing_id, key)
);

-- Further metadata as JSON per source, without schema changes.
CREATE TABLE listing_metadata (
    listing_id     TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    source         TEXT NOT NULL,
    schema_version INTEGER NOT NULL CHECK (schema_version >= 1),
    data           TEXT NOT NULL CHECK (json_valid(data)),
    synced_at      TEXT NOT NULL,
    PRIMARY KEY (listing_id, source)
);
