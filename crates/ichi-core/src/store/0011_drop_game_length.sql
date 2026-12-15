-- Migration 0011: HowLongToBeat removed (owner decision 2026-12-15); its noted times go with it.
-- 0010 stays in the list, because databases may already be at version 10 (forward-only, ADR-0005).
DROP TABLE IF EXISTS game_length;
