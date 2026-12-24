//! Character classes with CPython 3.13 semantics: `str.isspace` (regex `\s`), `str.isalnum`,
//! `str.isprintable`, regex `\w` and `\d`, generated into `data/` by `scripts/gen-tables.py`.

use std::sync::OnceLock;

fn parse_ranges(text: &'static str) -> Vec<(u32, u32)> {
    text.lines()
        .map(|line| {
            let (a, b) = line.split_once(' ').expect("range line has two fields");
            let a = u32::from_str_radix(a, 16).expect("hex range start");
            let b = u32::from_str_radix(b, 16).expect("hex range end");
            (a, b)
        })
        .collect()
}

fn in_ranges(table: &[(u32, u32)], c: char) -> bool {
    let cp = c as u32;
    table
        .binary_search_by(|&(a, b)| {
            if b < cp {
                std::cmp::Ordering::Less
            } else if a > cp {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

fn alnum_table() -> &'static [(u32, u32)] {
    static T: OnceLock<Vec<(u32, u32)>> = OnceLock::new();
    T.get_or_init(|| parse_ranges(include_str!("../../data/alnum.ranges")))
}

fn decimal_table() -> &'static [(u32, u32)] {
    static T: OnceLock<Vec<(u32, u32)>> = OnceLock::new();
    T.get_or_init(|| parse_ranges(include_str!("../../data/decimal.ranges")))
}

fn nonprintable_table() -> &'static [(u32, u32)] {
    static T: OnceLock<Vec<(u32, u32)>> = OnceLock::new();
    T.get_or_init(|| parse_ranges(include_str!("../../data/nonprintable.ranges")))
}

/// `str.isprintable()` for one character: what `repr()` leaves unescaped.
#[inline]
pub fn is_printable(c: char) -> bool {
    if c.is_ascii() {
        return (' '..='~').contains(&c);
    }
    !in_ranges(nonprintable_table(), c)
}

/// `str.isspace()`, which is also what `\s` matches in a `str` pattern.
#[inline]
pub fn is_space(c: char) -> bool {
    match c {
        '\t'..='\r' | '\x1c'..='\x20' | '\u{85}' | '\u{a0}' => true,
        _ if (c as u32) < 0x1680 => false,
        '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' => true,
        '\u{202f}' | '\u{205f}' | '\u{3000}' => true,
        _ => false,
    }
}

/// `str.isalnum()` for one character.
#[inline]
pub fn is_alnum(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    in_ranges(alnum_table(), c)
}

/// Regex `\w` in a `str` pattern.
#[inline]
pub fn is_word(c: char) -> bool {
    c == '_' || is_alnum(c)
}

/// Regex `\d` in a `str` pattern (Unicode category Nd).
#[inline]
pub fn is_decimal(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_digit();
    }
    in_ranges(decimal_table(), c)
}

/// The digit value of a Unicode decimal digit (every Nd run starts at a zero).
pub fn decimal_value(c: char) -> Option<u32> {
    let cp = c as u32;
    let t = decimal_table();
    let i = t.partition_point(|&(_, b)| b < cp);
    let &(a, b) = t.get(i)?;
    (a <= cp && cp <= b).then(|| (cp - a) % 10)
}

/// `str.strip()` with no argument.
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `str.lstrip()` with no argument.
pub fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `str.rstrip()` with no argument.
pub fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// Replace every run of `\s` with one space (`re.sub(r'\s+', ' ', s)`).
pub fn collapse_space(s: &str, out: &mut String) {
    let mut in_run = false;
    for c in s.chars() {
        if is_space(c) {
            if !in_run {
                out.push(' ');
                in_run = true;
            }
        } else {
            out.push(c);
            in_run = false;
        }
    }
}

/// Number of code points, Python's `len()`.
#[inline]
pub fn py_len(s: &str) -> usize {
    if s.is_ascii() {
        s.len()
    } else {
        s.chars().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_match_cpython() {
        assert!(is_space('\x1f') && is_space('\u{3000}') && !is_space('\u{200b}'));
        assert!(is_alnum('é') && is_alnum('中') && is_alnum('²') && !is_alnum('_'));
        assert!(is_word('_') && is_decimal('٣') && !is_decimal('²'));
        assert!(is_printable('é') && !is_printable('\u{a0}') && !is_printable('\u{200b}'));
        let mut s = String::new();
        collapse_space("a \t\u{a0}b  ", &mut s);
        assert_eq!(s, "a b ");
        assert_eq!(strip("\u{2003} x \u{85}"), "x");
    }
}
