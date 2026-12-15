-- Recognize existing Steam libraries that predate source configuration. A removed row records a user choice.
INSERT INTO platform_source (platform, local_enabled, added_at)
SELECT 'steam', 1, strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE EXISTS (SELECT 1 FROM platform_listing WHERE platform = 'steam')
  AND NOT EXISTS (SELECT 1 FROM platform_source WHERE platform = 'steam');

INSERT INTO setting (key, value, updated_at)
SELECT 'onboarding_completed', '1', strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
WHERE EXISTS (SELECT 1 FROM game) OR EXISTS (SELECT 1 FROM platform_source)
ON CONFLICT(key) DO UPDATE SET value = '1', updated_at = excluded.updated_at WHERE setting.value <> '1';
