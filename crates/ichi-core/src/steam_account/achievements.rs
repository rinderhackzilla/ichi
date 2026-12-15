use crate::accounts::{AccountError, Achievement};
use crate::domain::{now_unix, unix_to_iso, CoreErrorCode as Code};
use serde_json::Value;
use std::collections::HashSet;
use std::time::Duration;

const ATTEMPTS: u32 = 3;
const MAX_INLINE_RETRY: Duration = Duration::from_secs(5);

/// Only transport failures and short server backoffs are retried.
pub(super) fn with_retries<T>(
    mut request: impl FnMut() -> Result<T, AccountError>,
    mut wait: impl FnMut(Duration) -> Result<(), AccountError>,
) -> Result<T, AccountError> {
    for attempt in 0..ATTEMPTS - 1 {
        let error = match request() {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        let backoff = Duration::from_secs(2 << attempt);
        let delay = match (error.code, error.retry_after_sec) {
            (Code::AccountUnreachable, _) | (Code::AccountRateLimited, None) => backoff,
            (Code::AccountRateLimited, Some(seconds)) => {
                Duration::from_secs(seconds.into()).max(backoff)
            }
            _ => return Err(error),
        };
        if delay > MAX_INLINE_RETRY {
            return Err(error);
        }
        wait(delay)?;
    }
    request()
}

/// Steam uses HTTP 400 for titles without stats and HTTP 403 when achievements are private.
/// These statuses alone do not identify the cause. Only classify known structured messages.
pub(super) fn parse(
    status: u16,
    body: &[u8],
    expected_steam_id: &str,
) -> Result<Option<Vec<Achievement>>, AccountError> {
    let response: Option<Value> = serde_json::from_slice(body).ok();
    let stats = response
        .as_ref()
        .and_then(|v| v.get("playerstats"))
        .and_then(Value::as_object);
    if let Some(message) = stats.and_then(|m| m.get("error")).and_then(Value::as_str) {
        match message
            .trim()
            .trim_end_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "profile is not public" | "profile is private" | "profil ist nicht öffentlich" => {
                return Err(Code::AccountProfilePrivate.into());
            }
            "requested app has no stats"
            | "requested app has no achievements"
            | "user has no stats"
            | "no stats available"
            | "user does not own this game" => return Ok(None),
            "invalid api key" | "api key is invalid" => return Err(Code::AuthExpired.into()),
            "invalid appid" | "invalid steamid" | "missing appid" | "missing steamid" => {
                return Err(Code::InvalidInput.into());
            }
            _ => (),
        }
    }
    match status {
        200 => (),
        400 => return Err(Code::InvalidInput.into()),
        403 => return Err(Code::AdapterUnavailable.into()),
        _ => return Err(Code::AccountFormatChanged.into()),
    }
    let bad = Code::AccountFormatChanged;
    let stats = stats.ok_or(bad)?;
    if stats.get("success").and_then(Value::as_bool) != Some(true) {
        return Err(bad.into());
    }
    if let Some(id) = stats.get("steamID").or_else(|| stats.get("steamid")) {
        if id.as_str() != Some(expected_steam_id) {
            return Err(bad.into());
        }
    }
    let Some(entries) = stats.get("achievements") else {
        return Ok(Some(Vec::new()));
    };
    let entries = entries.as_array().ok_or(bad)?;
    let now = now_unix();
    let mut keys = HashSet::new();
    entries
        .iter()
        .map(|item| {
            let text = |key| item.get(key).and_then(Value::as_str).map(str::to_owned);
            let key = text("apiname")
                .filter(|key| !key.is_empty() && keys.insert(key.clone()))
                .ok_or(bad)?;
            let unlocked_at = match item.get("achieved").and_then(Value::as_u64) {
                Some(0) => None,
                Some(1) => Some(
                    super::timestamp(item.get("unlocktime"), now).unwrap_or_else(|| unix_to_iso(0)),
                ),
                _ => return Err(bad.into()),
            };
            Ok(Achievement {
                name: text("name").unwrap_or_else(|| key.clone()),
                key,
                description: text("description"),
                hidden: false,
                unlocked_at,
                rarity: None,
            })
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "76561197960265729";

    fn error(status: u16, body: &[u8]) -> Code {
        match parse(status, body, ID) {
            Err(error) => error.code,
            Ok(_) => panic!("expected an error"),
        }
    }

    #[test]
    fn imports_successful_responses_for_the_requested_account() {
        let parsed = parse(
            200,
            br#"{"playerstats":{"success":true,"steamID":"76561197960265729","achievements":[
            {"apiname":"a","achieved":1,"unlocktime":1764000000},
            {"apiname":"b","achieved":0}
        ]}}"#,
            ID,
        )
        .unwrap()
        .unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(
            parsed[0].unlocked_at.as_deref(),
            Some("2025-11-24T16:00:00Z")
        );
        assert!(parsed[1].unlocked_at.is_none());
        let mut store = crate::store::Store::open_in_memory().unwrap();
        let snapshot = crate::accounts::AccountSnapshot {
            entitlements: vec![("220".into(), "Test Game".into())],
            achievements: parsed.into_iter().map(|row| ("220".into(), row)).collect(),
            ..Default::default()
        };
        crate::library::reconcile_account(
            store.conn_mut(),
            crate::domain::Platform::Steam,
            &snapshot,
            "2026-12-11T12:00:00Z",
        )
        .unwrap();
        let saved: (i64, i64) = store
            .conn()
            .query_row(
                "SELECT count(*), count(unlocked_at) FROM achievement",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(saved, (2, 1));
        assert_eq!(
            error(
                200,
                br#"{"playerstats":{"success":true,"steamID":"76561197960265730"}}"#
            ),
            Code::AccountFormatChanged
        );
        assert_eq!(
            error(
                200,
                br#"{"playerstats":{"success":true,"achievements":[{"achieved":1}]}}"#
            ),
            Code::AccountFormatChanged
        );
        assert_eq!(
            error(
                200,
                br#"{"playerstats":{"success":false,"error":"unknown response"}}"#
            ),
            Code::AccountFormatChanged
        );
    }

    #[test]
    fn distinguishes_private_absent_invalid_and_denied() {
        let private = br#"{"playerstats":{"success":false,"error":"Profile is not public"}}"#;
        assert_eq!(error(403, private), Code::AccountProfilePrivate);
        assert_eq!(error(200, private), Code::AccountProfilePrivate);
        let absent = br#"{"playerstats":{"success":false,"error":"Requested app has no stats"}}"#;
        assert!(parse(400, absent, ID).unwrap().is_none());
        assert!(parse(
            200,
            br#"{"playerstats":{"success":true,"achievements":[]}}"#,
            ID
        )
        .unwrap()
        .unwrap()
        .is_empty());
        assert_eq!(
            error(
                400,
                br#"{"playerstats":{"success":false,"error":"Invalid appid"}}"#
            ),
            Code::InvalidInput
        );
        assert_eq!(error(403, b"Forbidden"), Code::AdapterUnavailable);
        assert_eq!(
            error(
                403,
                br#"{"playerstats":{"success":false,"error":"Invalid API key"}}"#
            ),
            Code::AuthExpired
        );
    }

    #[test]
    fn retries_only_transient_errors_and_honors_the_budget() {
        for (error, expected_delays) in [
            (Code::AccountUnreachable.into(), vec![2, 4]),
            (
                AccountError {
                    code: Code::AccountRateLimited,
                    retry_after_sec: Some(5),
                },
                vec![5, 5],
            ),
            (
                AccountError {
                    code: Code::AccountRateLimited,
                    retry_after_sec: Some(30),
                },
                vec![],
            ),
            (Code::AccountProfilePrivate.into(), vec![]),
            (Code::InvalidInput.into(), vec![]),
        ] {
            let mut attempts = 0;
            let mut delays = Vec::new();
            let result = with_retries(
                || {
                    attempts += 1;
                    Err::<(), _>(error)
                },
                |delay| {
                    delays.push(delay.as_secs());
                    Ok(())
                },
            );
            assert_eq!(result, Err(error));
            assert_eq!(attempts, expected_delays.len() + 1);
            assert_eq!(delays, expected_delays);
        }
        let mut attempts = 0;
        let result = with_retries(
            || {
                attempts += 1;
                if attempts == 1 {
                    Err(Code::AccountUnreachable.into())
                } else {
                    Ok(7)
                }
            },
            |_| Ok(()),
        );
        assert_eq!(result, Ok(7));
        let cancelled = with_retries(
            || Err::<(), _>(Code::AccountUnreachable.into()),
            |_| Err(Code::AuthCancelled.into()),
        );
        assert_eq!(cancelled, Err(Code::AuthCancelled.into()));
    }
}
