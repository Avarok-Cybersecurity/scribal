//! Where a start tag, comment or marked section ends: `locatestarttagend_tolerant`,
//! `locatetagend`, `commentclose`, `commentabruptclose` and `_markupbase`'s marked-section closes,
//! written out by hand.

use super::scan::{
    attr_name_end, attr_value, skip_tag_name, skip_ws, skip_ws_or_lone_slash, skip_ws_or_slash,
    LEGACY, WHATWG,
};

/// `locatestarttagend_tolerant.match(s, i).end()`; `s[i]` is `<` followed by a letter. With
/// `comma`, a value is followed by `(?:\s*,)*` (3.9.0) instead of `\s*`.
pub fn locate_starttag_end(s: &str, i: usize, comma: bool) -> usize {
    let mut p = skip_tag_name(s, i + 2, LEGACY);
    p = skip_ws_or_slash(s, p, LEGACY);
    while let Some(name_end) = attr_name_end(s, p, LEGACY) {
        p = name_end;
        if let Some((end, _)) = attr_value(s, p, LEGACY) {
            p = if comma {
                skip_commas(s, end)
            } else {
                skip_ws(s, end, LEGACY)
            };
        }
        p = skip_ws_or_lone_slash(s, p, LEGACY);
    }
    skip_ws(s, p, LEGACY)
}

/// `(?:\s*,)*` at `p`: whitespace is kept only when a comma follows it.
fn skip_commas(s: &str, mut p: usize) -> usize {
    loop {
        let q = skip_ws(s, p, LEGACY);
        if s.as_bytes().get(q) != Some(&b',') {
            return p;
        }
        p = q + 1;
    }
}

/// `locatetagend.match(s, p)` where `s[p]` is the tag name's first letter: the end of the tag
/// when it closes with `>`, or `None` while it may continue in later input.
pub fn locate_tag_end(s: &str, p: usize) -> Option<usize> {
    let mut p = skip_tag_name(s, p + 1, WHATWG);
    p = skip_ws_or_slash(s, p, WHATWG);
    while let Some(name_end) = attr_name_end(s, p, WHATWG) {
        p = name_end;
        if let Some((end, _)) = attr_value(s, p, WHATWG) {
            p = end;
        }
        p = skip_ws_or_slash(s, p, WHATWG);
    }
    (s.as_bytes().get(p) == Some(&b'>')).then_some(p + 1)
}

/// Search for `--\s*>` from `from`; returns the match end.
pub fn legacy_comment_close(s: &str, from: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut at = from;
    while at <= b.len() {
        let start = at + memchr::memmem::find(&b[at..], b"--")?;
        let p = skip_ws(s, start + 2, LEGACY);
        if b.get(p) == Some(&b'>') {
            return Some(p + 1);
        }
        at = start + 1;
    }
    None
}

/// Search for `--!?>` from `from`; returns the match end.
pub fn comment_close(s: &str, from: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut at = from;
    while at <= b.len() {
        let p = at + memchr::memmem::find(&b[at..], b"--")?;
        match (b.get(p + 2), b.get(p + 3)) {
            (Some(b'>'), _) => return Some(p + 3),
            (Some(b'!'), Some(b'>')) => return Some(p + 4),
            _ => at = p + 1,
        }
    }
    None
}

/// `-?>` matched at `at`; returns the match end.
pub fn comment_abrupt_close(s: &str, at: usize) -> Option<usize> {
    match (s.as_bytes().get(at), s.as_bytes().get(at + 1)) {
        (Some(b'-'), Some(b'>')) => Some(at + 2),
        (Some(b'>'), _) => Some(at + 1),
        _ => None,
    }
}

/// Search for `]\s*]\s*>` (`double`) or `]\s*>` from `from`; returns the match end.
pub fn marked_close(s: &str, from: usize, double: bool) -> Option<usize> {
    let b = s.as_bytes();
    let mut at = from;
    while let Some(off) = memchr::memchr(b']', &b[at.min(b.len())..]) {
        let start = at + off;
        let mut p = skip_ws(s, start + 1, LEGACY);
        let ok = if double {
            b.get(p) == Some(&b']') && {
                p = skip_ws(s, p + 1, LEGACY);
                b.get(p) == Some(&b'>')
            }
        } else {
            b.get(p) == Some(&b'>')
        };
        if ok {
            return Some(p + 1);
        }
        at = start + 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_comma_after_a_value_is_part_of_the_tag_only_in_3_9_0() {
        // `<a b=c ,d>`: 3.9.0 takes ` ,` after the value, then cannot start an attribute at
        // `d`; later revisions read `,d` as the next attribute name.
        assert_eq!(locate_starttag_end("<a b=c ,d>", 0, true), 8);
        assert_eq!(locate_starttag_end("<a b=c ,d>", 0, false), 9);
        assert_eq!(locate_starttag_end("<a b=\"c\",d>", 0, true), 9);
    }

    #[test]
    fn whatwg_tags_end_only_at_a_closing_bracket() {
        assert_eq!(locate_tag_end("<a b='x>", 1), None);
        assert_eq!(locate_tag_end("<a b= 'x>", 1), Some(9));
        assert_eq!(locate_tag_end("<a b=c/>", 1), Some(8));
        assert_eq!(comment_close("<!--x--!>", 4), Some(9));
        assert_eq!(comment_abrupt_close("<!--->", 4), Some(6));
    }
}
