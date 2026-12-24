//! Hand-written equivalents of the tag and attribute regular expressions in CPython's
//! `html/parser.py`, over byte offsets into a `&str`. The legacy patterns use `\s` (Unicode
//! whitespace) and `=+`; the WHATWG ones (3.13.6 and the backports) use `[\t\n\r\f ]` and a single
//! `=`. `Lexis` carries that difference so both share one implementation.

use crate::text::chars::is_space;

/// The character classes one revision's tag patterns are written with. Each is a type, so the
/// scanning code is compiled once per pattern family with the classes inlined.
pub trait Lexis: Copy {
    /// A tag name stops at NUL (`[^\t\n\r\f />\x00]*`).
    const NUL_ENDS_NAME: bool;
    /// The value indicator is `=+`, not `=`.
    const MULTI_EQ: bool;
    /// What the patterns' whitespace class matches.
    fn ws(c: char) -> bool;
}

/// `\s` (Unicode whitespace), `=+`, names stop at NUL.
#[derive(Clone, Copy, Debug)]
pub struct Legacy;

/// `[\t\n\r\f ]`, a single `=`.
#[derive(Clone, Copy, Debug)]
pub struct Whatwg;

pub const LEGACY: Legacy = Legacy;
pub const WHATWG: Whatwg = Whatwg;

impl Lexis for Legacy {
    const NUL_ENDS_NAME: bool = true;
    const MULTI_EQ: bool = true;
    #[inline]
    fn ws(c: char) -> bool {
        is_space(c)
    }
}

impl Lexis for Whatwg {
    const NUL_ENDS_NAME: bool = false;
    const MULTI_EQ: bool = false;
    #[inline]
    fn ws(c: char) -> bool {
        matches!(c, '\t' | '\n' | '\r' | '\x0c' | ' ')
    }
}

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

/// `\s*` (or `[\t\n\r\f ]*`).
#[inline]
pub fn skip_ws<L: Lexis>(s: &str, i: usize, _: L) -> usize {
    skip_while(s, i, |c| L::ws(c))
}

/// `[\s/]*` (or `[\t\n\r\f /]*`).
#[inline]
pub fn skip_ws_or_slash<L: Lexis>(s: &str, i: usize, _: L) -> usize {
    skip_while(s, i, |c| c == '/' || L::ws(c))
}

/// `(?:\s|/(?!>))*` (or with `[\t\n\r\f ]`).
pub fn skip_ws_or_lone_slash<L: Lexis>(s: &str, mut i: usize, _: L) -> usize {
    let b = s.as_bytes();
    loop {
        match char_at(s, i) {
            Some('/') if b.get(i + 1) != Some(&b'>') => i += 1,
            Some(c) if L::ws(c) => i += c.len_utf8(),
            _ => return i,
        }
    }
}

/// The tag-name tail, `[^\t\n\r\f />\x00]*` (or without `\x00`).
pub fn skip_tag_name<L: Lexis>(s: &str, i: usize, _: L) -> usize {
    skip_while(s, i, |c| {
        !matches!(c, '\t' | '\n' | '\r' | '\x0c' | ' ' | '/' | '>')
            && !(L::NUL_ENDS_NAME && c == '\0')
    })
}

/// `[a-zA-Z]` and the tag-name tail at `i`: the end of the tag name, if one starts here.
pub fn tag_name_end<L: Lexis>(s: &str, i: usize, lx: L) -> Option<usize> {
    match s.as_bytes().get(i) {
        Some(c) if c.is_ascii_alphabetic() => Some(skip_tag_name(s, i + 1, lx)),
        _ => None,
    }
}

/// The value group of `attrfind_tolerant` and the tag-end patterns, with the regex engine's
/// backtracking: `\s*=+\s*('[^']*'|"[^"]*"|(?!['"])[^>\s]*)`, or `[\t\n\r\f ]*=[\t\n\r\f ]*...`.
/// Returns (end, value span) when it matches at `i`.
pub fn attr_value<L: Lexis>(s: &str, i: usize, lx: L) -> Option<(usize, (usize, usize))> {
    let b = s.as_bytes();
    let eq_start = skip_ws(s, i, lx);
    let eqs = b[eq_start..].iter().take_while(|&&c| c == b'=').count();
    let eq_end = eq_start + if L::MULTI_EQ { eqs } else { eqs.min(1) };
    if eq_end == eq_start {
        return None;
    }
    let v = skip_ws(s, eq_end, lx);
    if let Some(span) = value_at(s, v, lx) {
        return Some((span.1, span));
    }
    // The value starts with an unclosed quote: give back one space, or else one '='.
    if v > eq_end {
        let back = v - char_before(s, v).map_or(1, char::len_utf8);
        return Some((back, (back, back)));
    }
    if eq_end - eq_start > 1 {
        let start = eq_end - 1;
        let end = bare_value_end(s, start, lx);
        return Some((end, (start, end)));
    }
    None
}

fn bare_value_end<L: Lexis>(s: &str, i: usize, _: L) -> usize {
    skip_while(s, i, |c| c != '>' && !L::ws(c))
}

fn value_at<L: Lexis>(s: &str, v: usize, lx: L) -> Option<(usize, usize)> {
    match s.as_bytes().get(v) {
        Some(&q @ (b'\'' | b'"')) => {
            memchr::memchr(q, &s.as_bytes()[v + 1..]).map(|off| (v, v + 1 + off + 1))
        }
        _ => Some((v, bare_value_end(s, v, lx))),
    }
}

/// `(?<=['"\s/])[^\s/>][^\s/=>]*` at `i` (or with `[\t\n\r\f ]`): the end of an attribute name.
pub fn attr_name_end<L: Lexis>(s: &str, i: usize, _: L) -> Option<usize> {
    let before = char_before(s, i)?;
    if !(before == '\'' || before == '"' || before == '/' || L::ws(before)) {
        return None;
    }
    let first = char_at(s, i)?;
    if first == '/' || first == '>' || L::ws(first) {
        return None;
    }
    let j = i + first.len_utf8();
    Some(skip_while(s, j, |c| {
        !matches!(c, '/' | '=' | '>') && !L::ws(c)
    }))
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
    Some((end, skip_ws(s, end, LEGACY)))
}
