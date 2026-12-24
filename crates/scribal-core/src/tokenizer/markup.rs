//! Comments, declarations, marked sections, processing instructions and references, ported from
//! CPython's `html/parser.py` and `_markupbase.py`. Offsets returned as `isize`, `-1` meaning
//! "not terminated yet", as in CPython.

use super::locate::{comment_abrupt_close, comment_close, legacy_comment_close, marked_close};
use super::revision::{Features, MarkedSections};
use super::scan::decl_name;
use crate::error::{py_repr, Error, ErrorKind, Result};

/// `<!--`: returns the end of the comment or -1.
pub fn parse_comment(raw: &str, i: usize, f: Features) -> isize {
    let from = i + 4;
    let end = if !f.whatwg_tags {
        legacy_comment_close(raw, from)
    } else if f.abrupt_comment_first {
        comment_abrupt_close(raw, from).or_else(|| comment_close(raw, from))
    } else {
        comment_close(raw, from).or_else(|| comment_abrupt_close(raw, from))
    };
    end.map_or(-1, |e| e as isize)
}

/// The offset after the first `>` at or after `from`, or -1.
fn past_gt(raw: &str, from: usize) -> isize {
    raw[from..]
        .find('>')
        .map_or(-1, |off| (from + off + 1) as isize)
}

/// `<?`: processing instruction up to the first `>`.
pub fn parse_pi(raw: &str, i: usize) -> isize {
    past_gt(raw, i + 2)
}

/// `<!...>` or `</...>` read as a comment up to the first `>`.
pub fn parse_bogus_comment(raw: &str, i: usize) -> isize {
    past_gt(raw, i + 2)
}

/// `<!` followed by something other than `--`.
pub fn parse_html_declaration(raw: &str, i: usize, f: Features) -> Result<isize> {
    let rest = &raw[i..];
    if rest.starts_with("<!--") {
        return Ok(parse_comment(raw, i, f));
    }
    match f.marked_sections {
        MarkedSections::Any if rest.starts_with("<![") => {
            return parse_marked_section(raw, i, f.base_error)
        }
        MarkedSections::CdataOnly if rest.starts_with("<![CDATA[") => {
            return parse_marked_section(raw, i, f.base_error)
        }
        MarkedSections::CdataToClose if rest.starts_with("<![CDATA[") => {
            return Ok(raw[i + 9..]
                .find("]]>")
                .map_or(-1, |off| (i + 9 + off + 3) as isize));
        }
        _ => {}
    }
    let head = raw.as_bytes().get(i..i + 9);
    if head.is_some_and(|h| h.eq_ignore_ascii_case(b"<!doctype")) {
        return Ok(past_gt(raw, i + 9));
    }
    Ok(parse_bogus_comment(raw, i))
}

/// An error `_markupbase` raises: `AssertionError(message)` from 3.10 on, and in 3.9 a call to
/// `error()`, which `HTMLParser` no longer overrides.
fn base_error(base: bool, message: String) -> Error {
    if base {
        Error::new(
            ErrorKind::NotImplemented,
            "subclasses of ParserBase must override error()",
        )
    } else {
        Error::new(ErrorKind::Assertion, message)
    }
}

/// `_markupbase.ParserBase._scan_name`: (lower-cased name, end) or `None` at end of buffer.
fn scan_name(raw: &str, i: usize, declstart: usize, base: bool) -> Result<Option<(String, usize)>> {
    if i == raw.len() {
        return Ok(None);
    }
    match decl_name(raw, i) {
        Some((name_end, end)) => {
            if end == raw.len() {
                return Ok(None);
            }
            Ok(Some((raw[i..name_end].to_ascii_lowercase(), end)))
        }
        None => {
            let snippet: String = raw[declstart..].chars().take(20).collect();
            let message = format!("expected name token at {}", py_repr(&snippet));
            Err(base_error(base, message))
        }
    }
}

/// `<![`: CDATA, MS Office conditionals and the other SGML marked sections.
fn parse_marked_section(raw: &str, i: usize, base: bool) -> Result<isize> {
    let Some((name, j)) = scan_name(raw, i + 3, i, base)? else {
        return Ok(-1);
    };
    let double = match name.as_str() {
        "temp" | "cdata" | "ignore" | "include" | "rcdata" => true,
        "if" | "else" | "endif" => false,
        _ => {
            let keyword = py_repr(&raw[i + 3..j]);
            let message = format!("unknown status keyword {keyword} in marked section");
            return Err(base_error(base, message));
        }
    };
    Ok(marked_close(raw, i + 3, double).map_or(-1, |end| end as isize))
}

/// `&#(?:[0-9]+|[xX][0-9a-fA-F]+)[^0-9a-fA-F]` at `i`: (end of the name, resume offset).
pub fn match_charref(raw: &str, i: usize) -> Option<(usize, usize)> {
    let b = raw.as_bytes();
    let hex = matches!(b.get(i + 2), Some(b'x' | b'X'));
    let digits_start = if hex { i + 3 } else { i + 2 };
    let n = b[digits_start.min(b.len())..]
        .iter()
        .take_while(|c| {
            if hex {
                c.is_ascii_hexdigit()
            } else {
                c.is_ascii_digit()
            }
        })
        .count();
    let name_end = digits_start + n;
    let next = *b.get(name_end)?;
    if n == 0 || next.is_ascii_hexdigit() {
        return None;
    }
    Some((name_end, if next == b';' { name_end + 1 } else { name_end }))
}

/// `&#(?:[0-9]|[xX][0-9a-fA-F])` matches at `i`.
pub fn incomplete_charref(raw: &str, i: usize) -> bool {
    let b = raw.as_bytes();
    match b.get(i + 2) {
        Some(d) if d.is_ascii_digit() => true,
        Some(b'x' | b'X') => b.get(i + 3).is_some_and(u8::is_ascii_hexdigit),
        _ => false,
    }
}

/// `&([a-zA-Z][-.a-zA-Z0-9]*)[^a-zA-Z0-9]` at `i`, with backtracking over `-` and `.`.
pub fn match_entityref(raw: &str, i: usize) -> Option<(usize, usize)> {
    let b = raw.as_bytes();
    if !b.get(i + 1)?.is_ascii_alphabetic() {
        return None;
    }
    let greedy = i
        + 2
        + b[i + 2..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.'))
            .count();
    let mut e = greedy;
    loop {
        if let Some(&next) = b.get(e) {
            if !next.is_ascii_alphanumeric() {
                return Some((e, if next == b';' { e + 1 } else { e }));
            }
        }
        if e == i + 2 {
            return None;
        }
        e -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn references_follow_cpython_regexes() {
        assert_eq!(match_charref("&#65x", 0), Some((4, 4)));
        assert_eq!(match_charref("&#65a", 0), None);
        assert_eq!(match_charref("&#x41;", 0), Some((5, 6)));
        assert_eq!(match_entityref("&a-b", 0), Some((2, 2)));
        assert_eq!(match_entityref("&copy b", 0), Some((5, 5)));
        assert_eq!(match_entityref("&eacute", 0), None);
        assert!(incomplete_charref("&#1", 0));
        assert!(incomplete_charref("&#xa", 0));
        assert!(!incomplete_charref("&#x", 0));
        assert!(!incomplete_charref("&#xg", 0));
        assert!(!incomplete_charref("&#a1", 0));
    }
}
