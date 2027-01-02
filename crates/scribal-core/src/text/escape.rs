//! Markdown escaping: `utils.escape_md` and `utils.escape_md_section`, reproduced from the
//! interface's documented patterns (`config.RE_MD_*`).

use crate::text::chars::{is_decimal, is_space};

const BACKSLASH_ESCAPABLE: &[u8] = b"\\`*_{}[]()#+-.!";
const SNOB_ESCAPABLE: &[u8] = b"`*_{}[]()#!";

/// `utils.escape_md`: a backslash before each of `\ [ ] ( )`.
pub fn escape_md(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    for c in text.chars() {
        if matches!(c, '\\' | '[' | ']' | '(' | ')') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Which line-start escape to apply: `^(\s*\d+)(\.)(?=\s)`, `^(\s*)(\+)(?=\s)` or
/// `^(\s*)(-)(?=\s|-)`, each a separate MULTILINE pass in that order.
#[derive(Clone, Copy)]
enum LineStart {
    Dot,
    Plus,
    Dash,
}

/// The first character of each line that is not white space. White space crosses lines, so lines
/// that are blank share the character after them, which is given once: every line start before it
/// matches the same way.
fn line_inks(s: &str) -> impl Iterator<Item = usize> + '_ {
    let mut seen = None;
    let starts = std::iter::once(0).chain(s.match_indices('\n').map(|(i, _)| i + 1));
    starts.filter_map(move |start| {
        if seen.is_some_and(|p| start <= p) {
            return None;
        }
        let p = s.len() - s[start..].trim_start_matches(is_space).len();
        seen = Some(p);
        Some(p)
    })
}

/// Offset of the character to escape when the first ink of a line is at `p`, if any.
fn line_start_match(s: &str, p: usize, kind: LineStart) -> Option<usize> {
    let rest = &s[p..];
    let (target, after) = match kind {
        LineStart::Dot => {
            let digits = rest.len() - rest.trim_start_matches(is_decimal).len();
            if digits == 0 || !rest[digits..].starts_with('.') {
                return None;
            }
            (p + digits, &rest[digits + 1..])
        }
        LineStart::Plus => (p, rest.strip_prefix('+')?),
        LineStart::Dash => (p, rest.strip_prefix('-')?),
    };
    let next = after.chars().next()?;
    let ok = is_space(next) || (matches!(kind, LineStart::Dash) && next == '-');
    ok.then_some(target)
}

fn escape_line_starts(s: String, kind: LineStart) -> String {
    let targets: Vec<usize> = line_inks(&s)
        .filter_map(|p| line_start_match(&s, p, kind))
        .collect();
    if targets.is_empty() {
        return s;
    }
    let mut out = String::with_capacity(s.len() + targets.len());
    let mut last = 0;
    for t in targets {
        out.push_str(&s[last..t]);
        out.push('\\');
        last = t;
    }
    out.push_str(&s[last..]);
    out
}

fn needs_line_escape(s: &str) -> bool {
    line_inks(s).any(|p| s[p..].starts_with(['+', '-']) || s[p..].starts_with(is_decimal))
}

/// `utils.escape_md_section(text, snob)`.
pub fn escape_md_section(text: &str, snob: bool) -> String {
    let mut s = String::with_capacity(text.len() + 4);
    let bytes = text.as_bytes();
    let special = |c: u8| snob && SNOB_ESCAPABLE.contains(&c);
    if !bytes.iter().any(|&c| c == b'\\' || special(c)) {
        s.push_str(text);
    } else {
        for (i, c) in text.char_indices() {
            if c == '\\'
                && bytes
                    .get(i + 1)
                    .is_some_and(|n| BACKSLASH_ESCAPABLE.contains(n))
            {
                s.push('\\');
            }
            if c.is_ascii() && special(c as u8) {
                s.push('\\');
            }
            s.push(c);
        }
    }
    if !needs_line_escape(&s) {
        return s;
    }
    let s = escape_line_starts(s, LineStart::Dot);
    let s = escape_line_starts(s, LineStart::Plus);
    escape_line_starts(s, LineStart::Dash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_like_the_interface_patterns() {
        assert_eq!(escape_md("a\\b[c](d)*_"), "a\\\\b\\[c\\]\\(d\\)*_");
        assert_eq!(escape_md_section("1. x", false), "1\\. x");
        assert_eq!(escape_md_section("x\n- y", false), "x\n\\- y");
        assert_eq!(escape_md_section("---", false), "\\---");
        assert_eq!(escape_md_section("a\\*b \\a", false), "a\\\\*b \\a");
        assert_eq!(escape_md_section("a\\*b \\a", true), "a\\\\\\*b \\a");
        assert_eq!(escape_md_section("# h *a*", true), "\\# h \\*a\\*");
        assert_eq!(escape_md_section("  12. x\n+ y", false), "  12\\. x\n\\+ y");
        assert_eq!(escape_md_section("-", false), "-");
    }
}
