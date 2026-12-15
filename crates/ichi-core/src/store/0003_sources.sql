-- Migration 0003 (ADR-0016, ADR-0005): source configuration, working dir of manual games, manual/platform overlaps
-- (O-SM2), settings with the onboarding flag (RQ-ES6). Additive. New tables carry the full platform CHECK
-- (ADR-0005 Review M1), so they never need the rebuild that `platform_listing`/`adapter_status` will need.

-- No row or `removed_at` set = not configured: no scan, no status, no path index, no message (A1).
-- `root_override` NULL = use the detected launcher path. The account switch lives in `account_link` (ADR-0015).
CREATE TABLE platform_source (
    platform      TEXT PRIMARY KEY CHECK (platform IN ('steam', 'epic', 'gog', 'ubisoft', 'battlenet', 'ea')),
    local_enabled INTEGER NOT NULL DEFAULT 1 CHECK (local_enabled IN (0, 1)),
    root_override TEXT NULL,
    added_at      TEXT NOT NULL,
    removed_at    TEXT NULL
);

-- Manual games: start folder; NULL = folder of the exe.
ALTER TABLE installation ADD COLUMN working_dir TEXT NULL;

-- One row per detected pair, kept as history; `keep_both` is a permanent user decision (O-SM2).
CREATE TABLE manual_platform_overlap (
    manual_listing_id   TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    platform_listing_id TEXT NOT NULL REFERENCES platform_listing(id) ON DELETE RESTRICT,
    detected_at         TEXT NOT NULL,
    notified_at         TEXT NULL,
    decision            TEXT NULL CHECK (decision IN ('keep_both')),
    decided_at          TEXT NULL,
    PRIMARY KEY (manual_listing_id, platform_listing_id)
);

CREATE TABLE setting (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Q0: every platform with at least one listing in any state (also `removed`) counts as added; `local` is no platform.
INSERT INTO platform_source (platform, local_enabled, root_override, added_at)
SELECT DISTINCT platform, 1, NULL, strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
FROM platform_listing WHERE platform <> 'local';

-- AK-SM7: an upgrade with existing data must not show the first-start onboarding (ES-1).
INSERT INTO setting (key, value, updated_at)
SELECT 'onboarding_completed', '1', strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE EXISTS (SELECT 1 FROM platform_listing);
