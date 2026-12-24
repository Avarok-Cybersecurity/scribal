//! WHATWG named character references (as CPython's `html.entities.html5` lists them) and a
//! port of CPython 3.13.3's `html.unescape`, which the tokenizer applies to attribute values.

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<&'static str, String> {
    static T: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../data/entities.txt")
            .lines()
            .map(|line| {
                let mut fields = line.split(' ');
                let name = fields.next().expect("entity name");
                let value = fields
                    .map(|h| u32::from_str_radix(h, 16).expect("hex code point"))
                    .map(|cp| char::from_u32(cp).expect("valid code point"))
                    .collect();
                (name, value)
            })
            .collect()
    })
}

/// Look up a key of `html.entities.html5` (names with or without the trailing `;`).
pub fn html5(name: &str) -> Option<&'static str> {
    table().get(name).map(String::as_str)
}

/// The replacement CPython substitutes for a numeric reference in `html.unescape`.
fn invalid_charref(num: u32) -> Option<&'static str> {
    Some(match num {
        0x00 => "\u{fffd}",
        0x0d => "\r",
        0x80 => "\u{20ac}",
        0x81 => "\u{81}",
        0x82 => "\u{201a}",
        0x83 => "\u{0192}",
        0x84 => "\u{201e}",
        0x85 => "\u{2026}",
        0x86 => "\u{2020}",
        0x87 => "\u{2021}",
        0x88 => "\u{02c6}",
        0x89 => "\u{2030}",
        0x8a => "\u{0160}",
        0x8b => "\u{2039}",
        0x8c => "\u{0152}",
        0x8d => "\u{8d}",
        0x8e => "\u{017d}",
        0x8f => "\u{8f}",
        0x90 => "\u{90}",
        0x91 => "\u{2018}",
        0x92 => "\u{2019}",
        0x93 => "\u{201c}",
        0x94 => "\u{201d}",
        0x95 => "\u{2022}",
        0x96 => "\u{2013}",
        0x97 => "\u{2014}",
        0x98 => "\u{02dc}",
        0x99 => "\u{2122}",
        0x9a => "\u{0161}",
        0x9b => "\u{203a}",
        0x9c => "\u{0153}",
        0x9d => "\u{9d}",
        0x9e => "\u{017e}",
        0x9f => "\u{0178}",
        _ => return None,
    })
}

fn invalid_codepoint(num: u32) -> bool {
    matches!(num, 0x1..=0x8 | 0xb | 0xe..=0x1f | 0x7f..=0x9f | 0xfdd0..=0xfdef)
        || (num & 0xfffe == 0xfffe && num <= 0x10ffff)
}

/// Parse a run of digits in `radix`, saturating (huge values only need to exceed U+10FFFF).
pub fn parse_num(digits: &str, radix: u32) -> u64 {
    digits.chars().fold(0u64, |acc, c| {
        let d = c.to_digit(radix).expect("caller passes only digits") as u64;
        acc.saturating_mul(radix as u64).saturating_add(d)
    })
}

fn push_numeric(out: &mut String, num: u64) {
    if let Some(s) = u32::try_from(num).ok().and_then(invalid_charref) {
        out.push_str(s);
    } else if (0xd800..=0xdfff).contains(&num) || num > 0x10ffff {
        out.push('\u{fffd}');
    } else if !invalid_codepoint(num as u32) {
        out.push(char::from_u32(num as u32).expect("checked range"));
    }
}

/// Length in bytes of the reference body after `&` that `_charref` matches, if any.
fn match_ref(s: &str) -> Option<usize> {
    let b = s.as_bytes();
    if b.first() == Some(&b'#') {
        let hex = matches!(b.get(1), Some(b'x' | b'X'));
        let start = if hex { 2 } else { 1 };
        let n = b[start..]
            .iter()
            .take_while(|c| {
                if hex {
                    c.is_ascii_hexdigit()
                } else {
                    c.is_ascii_digit()
                }
            })
            .count();
        if n > 0 {
            let end = start + n;
            return Some(if b.get(end) == Some(&b';') {
                end + 1
            } else {
                end
            });
        }
    }
    let mut end = 0;
    for (count, (i, c)) in s.char_indices().enumerate() {
        if count == 32 || matches!(c, '\t' | '\n' | '\x0c' | ' ' | '<' | '&' | '#' | ';') {
            break;
        }
        end = i + c.len_utf8();
    }
    if end == 0 {
        return None;
    }
    Some(if s[end..].starts_with(';') {
        end + 1
    } else {
        end
    })
}

fn replace_named(out: &mut String, s: &str) {
    if let Some(v) = html5(s) {
        out.push_str(v);
        return;
    }
    let bounds: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
    for x in (2..bounds.len()).rev() {
        if let Some(v) = html5(&s[..bounds[x]]) {
            out.push_str(v);
            out.push_str(&s[bounds[x]..]);
            return;
        }
    }
    out.push('&');
    out.push_str(s);
}

/// `html.unescape(s)`.
pub fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let body = &rest[pos + 1..];
        match match_ref(body) {
            Some(len) => {
                let r = &body[..len];
                if let Some(num) = r.strip_prefix('#') {
                    let num = num.trim_end_matches(';');
                    let value = match num.strip_prefix(['x', 'X']) {
                        Some(h) => parse_num(h, 16),
                        None => parse_num(num, 10),
                    };
                    push_numeric(&mut out, value);
                } else {
                    replace_named(&mut out, r);
                }
                rest = &body[len..];
            }
            None => {
                out.push('&');
                rest = body;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescape_matches_cpython() {
        assert_eq!(unescape("?a=1&amp;b=2"), "?a=1&b=2");
        assert_eq!(
            unescape("&ampx &notit; &#x41;&#0;&#1;&bogus"),
            "&x ¬it; A\u{fffd}&bogus"
        );
        assert_eq!(unescape("&#1114112;&#xD800;&#128;"), "\u{fffd}\u{fffd}€");
        assert_eq!(html5("NotEqualTilde;"), Some("\u{2242}\u{338}"));
    }
}
