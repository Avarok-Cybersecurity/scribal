//! Hand-written equivalents of the regular expressions in CPython 3.13.3's `html/parser.py`
//! and `_markupbase.py`, over byte offsets into a `&str`. Each function documents its pattern.

use crate::text::chars::is_space;

#[inline]
pub fn char_at(s: &str, i: usize) -> Option<char> {
    s.get(i..).and_then(|r| r.chars().next())
}

#[inline]
pub fn char_before(s: &str, i: usize) -> Option<char> {
    s[..i].chars().next_back()
}

/// Advance over characters satisfying `pred`, returning the new offset.
#[inline]
pub fn skip_while(s: &str, mut i: usize, pred: impl Fn(char) -> bool) -> usize {
    for c in s[i..].chars() {
        if !pred(c) {
            break;
        }
        i += c.len_utf8();
    }
    i
}

#[inline]
pub fn skip_space(s: &str, i: usize) -> usize {
    skip_while(s, i, is_space)
}

/// `(?:\s|/(?!>))*`
pub fn skip_space_or_lone_slash(s: &str, mut i: usize) -> usize {
    let b = s.as_bytes();
    loop {
        match char_at(s, i) {
            Some('/') if b.get(i + 1) != Some(&b'>') => i += 1,
            Some(c) if is_space(c) => i += c.len_utf8(),
            _ => return i,
        }
    }
}

/// `[^\t\n\r\f />\x00]*`, the tolerant tag-name tail.
pub fn skip_tag_name(s: &str, i: usize) -> usize {
    skip_while(s, i, |c| {
        !matches!(c, '\t' | '\n' | '\r' | '\x0c' | ' ' | '/' | '>' | '\0')
    })
}

/// `[a-zA-Z][^\t\n\r\f />\x00]*` at `i`: the end of the tag name, if one starts here.
pub fn tag_name_end(s: &str, i: usize) -> Option<usize> {
    match s.as_bytes().get(i) {
        Some(c) if c.is_ascii_alphabetic() => Some(skip_tag_name(s, i + 1)),
        _ => None,
    }
}

/// The value group shared by `attrfind_tolerant` and `locatestarttagend_tolerant`:
/// `\s*=+\s*('[^']*'|"[^"]*"|(?!['"])[^>\s]*)`, with the regex engine's backtracking.
/// Returns (end, value span) when it matches at `i`.
pub fn attr_value(s: &str, i: usize) -> Option<(usize, (usize, usize))> {
    let b = s.as_bytes();
    let eq_start = skip_space(s, i);
    let eq_end = eq_start + b[eq_start..].iter().take_while(|&&c| c == b'=').count();
    if eq_end == eq_start {
        return None;
    }
    let v = skip_space(s, eq_end);
    if let Some(span) = value_at(s, v) {
        return Some((span.1, span));
    }
    // The value starts with an unclosed quote: give back one space, or else one '='.
    if v > eq_end {
        let back = v - char_before(s, v).map_or(1, char::len_utf8);
        return Some((back, (back, back)));
    }
    if eq_end - eq_start > 1 {
        let start = eq_end - 1;
        let end = bare_value_end(s, start);
        return Some((end, (start, end)));
    }
    None
}

fn bare_value_end(s: &str, i: usize) -> usize {
    skip_while(s, i, |c| c != '>' && !is_space(c))
}

fn value_at(s: &str, v: usize) -> Option<(usize, usize)> {
    match s.as_bytes().get(v) {
        Some(&q @ (b'\'' | b'"')) => {
            memchr::memchr(q, &s.as_bytes()[v + 1..]).map(|off| (v, v + 1 + off + 1))
        }
        _ => Some((v, bare_value_end(s, v))),
    }
}

/// `(?<=['"\s/])[^\s/>][^\s/=>]*` at `i`: the end of an attribute name.
pub fn attr_name_end(s: &str, i: usize) -> Option<usize> {
    let before = char_before(s, i)?;
    if !(before == '\'' || before == '"' || before == '/' || is_space(before)) {
        return None;
    }
    let first = char_at(s, i)?;
    if first == '/' || first == '>' || is_space(first) {
        return None;
    }
    let j = i + first.len_utf8();
    Some(skip_while(s, j, |c| {
        !matches!(c, '/' | '=' | '>') && !is_space(c)
    }))
}

/// `locatestarttagend_tolerant.match(s, i).end()`; `s[i]` is `<` followed by a letter.
pub fn locate_starttag_end(s: &str, i: usize) -> usize {
    let mut p = skip_tag_name(s, i + 2);
    p = skip_while(s, p, |c| c == '/' || is_space(c));
    while let Some(name_end) = attr_name_end(s, p) {
        p = name_end;
        if let Some((end, _)) = attr_value(s, p) {
            p = skip_space(s, end);
        }
        p = skip_space_or_lone_slash(s, p);
    }
    skip_space(s, p)
}

/// Search for `--\s*>` from `from`; returns (match start, match end).
pub fn find_comment_close(s: &str, from: usize) -> Option<(usize, usize)> {
    find_close(s, from, b"--")
}

/// Search for `]\s*]\s*>` (`double`) or `]\s*>` from `from`.
pub fn find_marked_close(s: &str, from: usize, double: bool) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    let mut at = from;
    while let Some(off) = memchr::memchr(b']', &b[at.min(b.len())..]) {
        let start = at + off;
        let mut p = skip_space(s, start + 1);
        let ok = if double {
            b.get(p) == Some(&b']') && {
                p = skip_space(s, p + 1);
                b.get(p) == Some(&b'>')
            }
        } else {
            b.get(p) == Some(&b'>')
        };
        if ok {
            return Some((start, p + 1));
        }
        at = start + 1;
    }
    None
}

fn find_close(s: &str, from: usize, open: &[u8]) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    let mut at = from;
    while at <= b.len() {
        let start = at + memchr::memmem::find(&b[at..], open)?;
        let p = skip_space(s, start + open.len());
        if b.get(p) == Some(&b'>') {
            return Some((start, p + 1));
        }
        at = start + 1;
    }
    None
}

/// `[a-zA-Z][-_.a-zA-Z0-9]*\s*` at `i`: (name end, match end).
pub fn decl_name(s: &str, i: usize) -> Option<(usize, usize)> {
    let b = s.as_bytes();
    if !b.get(i)?.is_ascii_alphabetic() {
        return None;
    }
    let end = i
        + 1
        + b[i + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
            .count();
    Some((end, skip_space(s, end)))
}
