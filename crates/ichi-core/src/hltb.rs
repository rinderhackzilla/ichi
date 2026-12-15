//! HowLongToBeat links (ADR-0022). HowLongToBeat has no official interface, so ICHI does not fetch from it: the user
//! opens the site in the browser and notes the times on the game page. This module only builds the two addresses
//! ICHI opens, always on `https://howlongtobeat.com`, and reads a game number from a pasted link.

pub const HOST: &str = "howlongtobeat.com";

/// The game's page when its number is known, otherwise the site's search for the title.
pub fn page_url(hltb_id: Option<u32>, title: &str) -> String {
    match hltb_id {
        Some(id) => format!("https://{HOST}/game/{id}"),
        None => format!("https://{HOST}/?q={}", encode(title.trim())),
    }
}

/// A HowLongToBeat game number from what the user pasted: the number itself or a link to the game's page
/// (`https://howlongtobeat.com/game/12345`, with or without `www.`, extra path or query). `None` otherwise.
pub fn parse_id(input: &str) -> Option<u32> {
    let input = input.trim();
    let digits = |s: &str| (!s.is_empty() && s.len() <= 8 && s.bytes().all(|b| b.is_ascii_digit())).then(|| s.parse().ok()).flatten();
    if let Some(id) = digits(input) {
        return (id > 0).then_some(id);
    }
    let rest = input.strip_prefix("https://").or_else(|| input.strip_prefix("http://"))?;
    let rest = rest.strip_prefix("www.").unwrap_or(rest);
    let path = rest.strip_prefix(HOST)?.strip_prefix("/game/")?;
    let end = path.find(|c: char| !c.is_ascii_digit()).unwrap_or(path.len());
    digits(&path[..end]).filter(|id| *id > 0)
}

/// Percent-encodes a query value (RFC 3986 unreserved characters stay as they are).
fn encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_the_game_page_or_an_encoded_search() {
        assert_eq!(page_url(Some(68151), "Elden Ring"), "https://howlongtobeat.com/game/68151");
        assert_eq!(page_url(None, " Baldur's Gate 3 "), "https://howlongtobeat.com/?q=Baldur%27s%20Gate%203");
        assert_eq!(page_url(None, "Ökö & co/?#"), "https://howlongtobeat.com/?q=%C3%96k%C3%B6%20%26%20co%2F%3F%23");
    }

    #[test]
    fn reads_the_game_number_from_a_link_or_the_number() {
        assert_eq!(parse_id("68151"), Some(68151));
        assert_eq!(parse_id(" https://howlongtobeat.com/game/68151 "), Some(68151));
        assert_eq!(parse_id("https://www.howlongtobeat.com/game/68151/reviews?x=1"), Some(68151));
        for bad in ["", "0", "abc", "123456789", "https://evil.example/game/1", "https://howlongtobeat.com.evil.example/game/1",
            "https://howlongtobeat.com/user/1", "javascript:alert(1)"] {
            assert_eq!(parse_id(bad), None, "{bad}");
        }
    }
}
