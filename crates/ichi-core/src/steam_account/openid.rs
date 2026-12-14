//! Steam OpenID 2.0. The isolated window intercepts the one-time callback before navigation.
use crate::account_http::Http;
use crate::accounts::AccountError;
use crate::domain::{CoreErrorCode as Code, Platform};
use crate::secrets::Secret;
use reqwest::Url;
use std::collections::HashMap;
use std::time::Duration;

const PROVIDER: &str = "https://steamcommunity.com/openid/login";
const NS: &str = "http://specs.openid.net/auth/2.0";
const SELECT: &str = "http://specs.openid.net/auth/2.0/identifier_select";
const ID_PREFIX: &str = "https://steamcommunity.com/openid/id/";
pub const HOSTS: &[&str] = &["steamcommunity.com", "login.steampowered.com"];

pub struct OpenId {
    login: Url,
    callback: Url,
}

impl OpenId {
    pub fn new() -> Self {
        let token = uuid::Uuid::new_v4().simple();
        let callback = Url::parse(&format!("http://127.0.0.1:49152/openid/{token}")).unwrap();
        let mut login = Url::parse(PROVIDER).unwrap();
        login
            .query_pairs_mut()
            .append_pair("openid.ns", NS)
            .append_pair("openid.mode", "checkid_setup")
            .append_pair("openid.return_to", callback.as_str())
            .append_pair("openid.realm", "http://127.0.0.1:49152/")
            .append_pair("openid.identity", SELECT)
            .append_pair("openid.claimed_id", SELECT);
        Self { login, callback }
    }

    pub fn url(&self) -> &Url {
        &self.login
    }
    pub fn callback(&self) -> &Url {
        &self.callback
    }

    pub fn confirm(self, response: &Url) -> Result<Secret, AccountError> {
        let params = self.parameters(response)?;
        let id = params["openid.claimed_id"]
            .strip_prefix(ID_PREFIX)
            .ok_or(Code::AccountFormatChanged)?;
        let form: Vec<_> = params
            .iter()
            .map(|(key, value)| {
                (
                    *key,
                    if *key == "openid.mode" {
                        "check_authentication"
                    } else {
                        value.as_ref()
                    },
                )
            })
            .collect();
        let http = Http::new(
            Platform::Steam,
            &["steamcommunity.com"],
            Duration::from_secs(1),
        )?;
        let body = http.post_form(PROVIDER, &form)?;
        let body = std::str::from_utf8(&body).map_err(|_| Code::AccountFormatChanged)?;
        if !body.lines().any(|line| line.trim_end() == "is_valid:true") {
            return Err(Code::AuthRequired.into());
        }
        Ok(Secret::from(id))
    }

    fn parameters<'a>(
        &self,
        response: &'a Url,
    ) -> Result<HashMap<&'a str, std::borrow::Cow<'a, str>>, AccountError> {
        // URL query keys are decoded below; only the defined fixed protocol names are accepted.
        if !matches_callback(&self.callback, response) || response.as_str().len() > 16 * 1024 {
            return Err(Code::AccountFormatChanged.into());
        }
        let mut params = HashMap::new();
        for (key, value) in response.query_pairs() {
            if let Some(name) = [
                "openid.ns",
                "openid.mode",
                "openid.op_endpoint",
                "openid.claimed_id",
                "openid.identity",
                "openid.return_to",
                "openid.response_nonce",
                "openid.assoc_handle",
                "openid.signed",
                "openid.sig",
                "openid.invalidate_handle",
            ]
            .into_iter()
            .find(|name| *name == key)
            {
                if params.insert(name, value).is_some() {
                    return Err(Code::AccountFormatChanged.into());
                }
            }
        }
        let get = |key| params.get(key).map(|value| value.as_ref());
        if get("openid.mode") == Some("cancel") {
            return Err(Code::AuthCancelled.into());
        }
        let claimed = get("openid.claimed_id").ok_or(Code::AccountFormatChanged)?;
        let signed: Vec<_> = get("openid.signed").unwrap_or("").split(',').collect();
        if get("openid.mode") != Some("id_res")
            || get("openid.ns") != Some(NS)
            || get("openid.op_endpoint") != Some(PROVIDER)
            || get("openid.return_to") != Some(self.callback.as_str())
            || get("openid.identity") != Some(claimed)
            || !claimed.strip_prefix(ID_PREFIX).is_some_and(is_steam_id)
            || [
                "op_endpoint",
                "claimed_id",
                "identity",
                "return_to",
                "response_nonce",
                "assoc_handle",
            ]
            .iter()
            .any(|key| !signed.contains(key))
            || ["openid.sig", "openid.response_nonce", "openid.assoc_handle"]
                .iter()
                .any(|key| get(key).is_none_or(str::is_empty))
        {
            return Err(Code::AccountFormatChanged.into());
        }
        Ok(params)
    }
}

impl Default for OpenId {
    fn default() -> Self {
        Self::new()
    }
}

pub fn matches_callback(expected: &Url, response: &Url) -> bool {
    response.scheme() == expected.scheme()
        && response.origin() == expected.origin()
        && response.path() == expected.path()
        && response.fragment().is_none()
        && response.username().is_empty()
        && response.password().is_none()
}

pub(super) fn is_steam_id(id: &str) -> bool {
    id.len() == 17
        && id.bytes().all(|c| c.is_ascii_digit())
        && id
            .parse::<u64>()
            .is_ok_and(|id| (76_561_197_960_265_729..=76_561_202_255_233_023).contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn callback_is_one_time_and_duplicate_fields_are_rejected() {
        let attempt = OpenId::new();
        let alternate = OpenId::new();
        assert!(!matches_callback(attempt.callback(), alternate.callback()));
        let mut response = attempt.callback().clone();
        let id = "https://steamcommunity.com/openid/id/76561197960265729";
        response.query_pairs_mut().extend_pairs([
            ("openid.ns", NS),
            ("openid.mode", "id_res"),
            ("openid.op_endpoint", PROVIDER),
            ("openid.return_to", attempt.callback().as_str()),
            ("openid.claimed_id", id),
            ("openid.identity", id),
            ("openid.response_nonce", "test-nonce"),
            ("openid.assoc_handle", "test-handle"),
            ("openid.sig", "fixture-not-a-signature"),
            (
                "openid.signed",
                "op_endpoint,claimed_id,identity,return_to,response_nonce,assoc_handle",
            ),
        ]);
        assert!(
            attempt.parameters(&response).is_ok(),
            "local checks only; production also verifies with Steam"
        );
        assert!(alternate.parameters(&response).is_err());
        response
            .query_pairs_mut()
            .append_pair("openid.claimed_id", id);
        assert!(attempt.parameters(&response).is_err());
    }
}
