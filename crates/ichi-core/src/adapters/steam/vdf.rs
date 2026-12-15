//! Minimal text-KeyValues parser (ADR-0006): quoted strings, `{` `}`, escapes `\\` `\"`, `//` comments,
//! BOM, CRLF/LF, case-insensitive keys, depth and size limits. Errors mark the file as defective, never panic.
//! Only string values whose key passes `keep` are retained (data minimisation, e.g. never `LastOwner`).

pub const MAX_DEPTH: usize = 32;
pub const MAX_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Obj(Obj),
}

/// Ordered entries with lowercased keys.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Obj(pub Vec<(String, Value)>);

impl Obj {
    /// Last key wins (keys are compared lowercased).
    pub fn get(&self, key: &str) -> Option<&Value> {
        let key = key.to_lowercase();
        self.0.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| v)
    }
    pub fn str(&self, key: &str) -> Option<&str> {
        match self.get(key)? {
            Value::Str(s) => Some(s),
            Value::Obj(_) => None,
        }
    }
    pub fn obj(&self, key: &str) -> Option<&Obj> {
        match self.get(key)? {
            Value::Obj(o) => Some(o),
            Value::Str(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError;

enum Tok {
    Str(String),
    Open,
    Close,
}

struct Lexer<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Lexer<'_> {
    fn next(&mut self) -> Result<Option<Tok>, ParseError> {
        loop {
            match self.chars.next() {
                None => return Ok(None),
                Some(c) if c.is_whitespace() => {}
                Some('/') if self.chars.peek() == Some(&'/') => {
                    for c in self.chars.by_ref() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
                Some('{') => return Ok(Some(Tok::Open)),
                Some('}') => return Ok(Some(Tok::Close)),
                Some('"') => {
                    let mut s = String::new();
                    loop {
                        match self.chars.next().ok_or(ParseError)? {
                            '"' => return Ok(Some(Tok::Str(s))),
                            '\\' => match self.chars.next().ok_or(ParseError)? {
                                '\\' => s.push('\\'),
                                '"' => s.push('"'),
                                other => {
                                    // Unknown escape: keep it literally (tolerant parser).
                                    s.push('\\');
                                    s.push(other);
                                }
                            },
                            c => s.push(c),
                        }
                    }
                }
                Some(_) => return Err(ParseError), // unquoted tokens are not used by Steam's text files
            }
        }
    }
}

/// Parse bytes into the root object.
pub fn parse(bytes: &[u8], keep: &dyn Fn(&str) -> bool) -> Result<Obj, ParseError> {
    parse_limited(bytes, keep, MAX_BYTES)
}

pub(super) fn parse_limited(
    bytes: &[u8],
    keep: &dyn Fn(&str) -> bool,
    max_bytes: usize,
) -> Result<Obj, ParseError> {
    if bytes.len() > max_bytes {
        return Err(ParseError);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| ParseError)?;
    let mut lx = Lexer {
        chars: text.chars().peekable(),
    };
    let root = parse_obj(&mut lx, keep, 0, true)?;
    if root.0.is_empty() {
        return Err(ParseError);
    }
    Ok(root)
}

fn parse_obj(
    lx: &mut Lexer,
    keep: &dyn Fn(&str) -> bool,
    depth: usize,
    top: bool,
) -> Result<Obj, ParseError> {
    if depth > MAX_DEPTH {
        return Err(ParseError);
    }
    let mut obj = Obj::default();
    loop {
        let key = match lx.next()? {
            None if top => return Ok(obj),
            Some(Tok::Close) if !top => return Ok(obj),
            Some(Tok::Str(k)) => k.to_lowercase(),
            _ => return Err(ParseError),
        };
        match lx.next()? {
            Some(Tok::Str(v)) => {
                if keep(&key) {
                    obj.0.push((key, Value::Str(v)));
                }
            }
            Some(Tok::Open) => {
                let child = parse_obj(lx, keep, depth + 1, false)?;
                obj.0.push((key, Value::Obj(child)));
            }
            _ => return Err(ParseError),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(_: &str) -> bool {
        true
    }

    #[test]
    fn parses_bom_crlf_comments_escapes_and_case() {
        let src = "\u{feff}// c\r\n\"AppState\"\r\n{\r\n\t\"Name\"\t\t\"Quote \\\"x\\\" \\\\ y\"\r\n\t\"Sub\" { \"a\" \"1\" }\r\n}\r\n";
        let root = parse(src.as_bytes(), &all).unwrap();
        let st = root.obj("appstate").unwrap();
        assert_eq!(st.str("NAME"), Some("Quote \"x\" \\ y"));
        assert_eq!(st.obj("sub").unwrap().str("a"), Some("1"));
    }

    #[test]
    fn keep_filter_drops_values() {
        let root = parse(b"\"a\" { \"LastOwner\" \"7\" \"name\" \"n\" }", &|k| {
            k != "lastowner"
        })
        .unwrap();
        let a = root.obj("a").unwrap();
        assert_eq!(a.get("lastowner"), None);
        assert_eq!(a.str("name"), Some("n"));
    }

    #[test]
    fn rejects_defects() {
        for bad in [
            &b""[..],
            b"\"a\" { \"b\" \"c\"",
            b"\"a\" \"b",
            b"\"a\" }",
            b"x",
            b"\"a\" { \"b\" }",
            b"\xff\xfe",
        ] {
            assert_eq!(parse(bad, &all), Err(ParseError), "{bad:?}");
        }
        let deep = "\"k\" {".repeat(MAX_DEPTH + 2) + &"}".repeat(MAX_DEPTH + 2);
        assert_eq!(parse(deep.as_bytes(), &all), Err(ParseError));
        assert_eq!(parse(&vec![b' '; MAX_BYTES + 1], &all), Err(ParseError));
    }

    #[test]
    fn last_key_wins() {
        let root = parse(b"\"a\" { \"k\" \"1\" \"K\" \"2\" }", &all).unwrap();
        assert_eq!(root.obj("a").unwrap().str("k"), Some("2"));
    }
}
