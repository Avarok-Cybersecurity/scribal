//! `int(s, base)` for a `str`, in the two bases html2text uses (10, and 16 in `charref`): what it
//! accepts and the `ValueError` it raises otherwise, including the interpreter's digit limit.

use super::bigdec::BigDec;
use super::chars::{decimal_value, is_space};
use super::intlimit::IntLimit;
use crate::error::{py_repr, Error, ErrorKind, Result};
use std::borrow::Cow;

/// A parsed integer: its sign and its magnitude, saturated (callers only need to know that a
/// value exceeds U+10FFFF).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PyInt {
    pub negative: bool,
    pub magnitude: u64,
}

/// `int(s, base)` for `base` 10 or 16. CPython applies the digit limit to base 10 only.
pub fn parse(s: &str, base: u32, limit: IntLimit) -> Result<PyInt> {
    let (negative, digits) = literal(s, base, limit)?;
    let magnitude = digits.iter().fold(0u64, |acc, &d| {
        let v = char::from(d).to_digit(base).map_or(0, u64::from);
        acc.saturating_mul(u64::from(base)).saturating_add(v)
    });
    Ok(PyInt {
        negative,
        magnitude,
    })
}

/// `int(s)`, unbounded.
pub fn decimal(s: &str, limit: IntLimit) -> Result<BigDec> {
    let (negative, digits) = literal(s, 10, limit)?;
    Ok(BigDec::new(negative, &digits))
}

/// The sign and ASCII digits of a valid literal, or the `ValueError` `int()` raises: a bad
/// literal first, then a decimal one longer than the digit limit.
fn literal(s: &str, base: u32, limit: IntLimit) -> Result<(bool, Cow<'_, [u8]>)> {
    let Some((negative, digits)) = digits_of(s, base) else {
        let shown: String = py_repr(s).chars().take(200).collect();
        return Err(Error::new(
            ErrorKind::Value,
            format!("invalid literal for int() with base {base}: {shown}"),
        ));
    };
    if base == 10 {
        limit.check(digits.len(), true)?;
    }
    Ok((negative, digits))
}

/// Python first maps whitespace to ' ' and decimal digits of any script to ASCII; any other
/// non-ASCII character makes the literal invalid.
fn ascii_form(s: &str) -> Option<Vec<u8>> {
    s.chars()
        .map(|c| {
            if is_space(c) {
                Some(b' ')
            } else if let Some(d) = decimal_value(c) {
                Some(b'0' + d as u8)
            } else if c.is_ascii() && c != '\0' {
                Some(c as u8)
            } else {
                None
            }
        })
        .collect()
}

fn digits_of(s: &str, base: u32) -> Option<(bool, Cow<'_, [u8]>)> {
    if !s.is_empty() && s.bytes().all(|b| char::from(b).is_digit(base)) {
        return Some((false, Cow::Borrowed(s.as_bytes())));
    }
    let form = ascii_form(s)?;
    let text = std::str::from_utf8(&form).ok()?.trim_matches(' ');
    let (negative, mut rest) = match text.as_bytes().first() {
        Some(b'-') => (true, &text[1..]),
        Some(b'+') => (false, &text[1..]),
        _ => (false, text),
    };
    if base == 16 {
        if let Some(r) = rest.strip_prefix("0x").or_else(|| rest.strip_prefix("0X")) {
            rest = r.strip_prefix('_').unwrap_or(r);
        }
    }
    // One `_` may separate two digits.
    let mut prev_digit = false;
    let mut digits = Vec::with_capacity(rest.len());
    for c in rest.bytes() {
        if c == b'_' && prev_digit {
            prev_digit = false;
            continue;
        }
        char::from(c).to_digit(base)?;
        digits.push(c);
        prev_digit = true;
    }
    prev_digit.then_some((negative, Cow::Owned(digits)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(s: &str, base: u32) -> Option<(bool, u64)> {
        parse(s, base, IntLimit::NONE)
            .ok()
            .map(|v| (v.negative, v.magnitude))
    }

    #[test]
    fn accepts_what_python_int_accepts() {
        assert_eq!(ok(" 65 ", 10), Some((false, 65)));
        assert_eq!(ok("-65", 10), Some((true, 65)));
        assert_eq!(ok("1_0", 10), Some((false, 10)));
        assert_eq!(ok("٣٤", 10), Some((false, 34)));
        assert_eq!(ok("0x41", 16), Some((false, 0x41)));
        assert_eq!(ok("0x_41", 16), Some((false, 0x41)));
        assert_eq!(ok("\u{2009}41\n", 16), Some((false, 0x41)));
        for bad in [
            "", "_41", "1__0", "10_", "0x41", "12abc", "1 2", "+", "4\u{0}",
        ] {
            assert_eq!(ok(bad, 10), None, "{bad:?}");
        }
        assert_eq!(ok("x", 16), None);
    }

    #[test]
    fn the_error_quotes_at_most_200_characters_of_the_repr() {
        let e = parse("12abc", 10, IntLimit::NONE).unwrap_err();
        assert_eq!(e.message, "invalid literal for int() with base 10: '12abc'");
        let long = format!("1a{}", "z".repeat(300));
        let msg = parse(&long, 10, IntLimit::NONE).unwrap_err().message;
        assert_eq!(
            msg.chars().count(),
            "invalid literal for int() with base 10: ".len() + 200
        );
    }

    #[test]
    fn the_digit_limit_counts_decimal_digits_after_the_syntax_check() {
        let six = IntLimit {
            max_digits: 6,
            wording: crate::text::intlimit::LimitWording::Digits,
        };
        let long = format!("-{}", "1_".repeat(6) + "1");
        let e = parse(&long, 10, six).unwrap_err().message;
        assert!(e.contains("value has 7 digits"), "{e}");
        assert!(parse(&format!("{}x", "1".repeat(9)), 10, six)
            .unwrap_err()
            .message
            .starts_with("invalid literal"));
        assert!(parse(&"f".repeat(9), 16, six).is_ok());
        assert_eq!(decimal("0007", six).unwrap().to_str(six).unwrap(), "7");
    }
}
