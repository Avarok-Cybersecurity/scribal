//! End tags, comments, declarations, marked sections and references, ported from CPython
//! 3.13.3's `html/parser.py` and `_markupbase.py`. Offsets returned as `isize`, `-1` meaning
//! "not terminated yet", as in CPython.

use super::scan::{char_at, decl_name, find_comment_close, find_marked_close, skip_space};
use super::{Sink, Tokenizer};
use crate::error::{py_repr, Error, ErrorKind, Result};

/// `<!--`: returns the end of `--\s*>` or -1.
pub fn parse_comment(raw: &str, i: usize) -> isize {
    find_comment_close(raw, i + 4).map_or(-1, |(_, end)| end as isize)
}

/// `<?`: processing instruction up to the first `>`.
pub fn parse_pi(raw: &str, i: usize) -> isize {
    raw[i + 2..]
        .find('>')
        .map_or(-1, |off| (i + 2 + off + 1) as isize)
}

/// `<!` followed by something other than `--`.
pub fn parse_html_declaration(raw: &str, i: usize) -> Result<isize> {
    if raw[i..].starts_with("<!--") {
        return Ok(parse_comment(raw, i));
    }
    if raw[i..].starts_with("<![") {
        return parse_marked_section(raw, i);
    }
    let head = raw.as_bytes().get(i..i + 9);
    if head.is_some_and(|h| h.eq_ignore_ascii_case(b"<!doctype")) {
        return Ok(raw[i + 9..]
            .find('>')
            .map_or(-1, |off| (i + 9 + off + 1) as isize));
    }
    Ok(parse_bogus_comment(raw, i))
}

/// `<!...>` or `</...>` read as a comment up to the first `>`.
pub fn parse_bogus_comment(raw: &str, i: usize) -> isize {
    raw[i + 2..]
        .find('>')
        .map_or(-1, |off| (i + 2 + off + 1) as isize)
}

/// `_markupbase.ParserBase._scan_name`: (lower-cased name, end) or `None` at end of buffer.
fn scan_name(raw: &str, i: usize, declstart: usize) -> Result<Option<(String, usize)>> {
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
            Err(Error::new(
                ErrorKind::Assertion,
                format!("expected name token at {}", py_repr(&snippet)),
            ))
        }
    }
}

/// `<![`: CDATA, MS Office conditionals and the other SGML marked sections.
fn parse_marked_section(raw: &str, i: usize) -> Result<isize> {
    let Some((name, j)) = scan_name(raw, i + 3, i)? else {
        return Ok(-1);
    };
    let double = match name.as_str() {
        "temp" | "cdata" | "ignore" | "include" | "rcdata" => true,
        "if" | "else" | "endif" => false,
        _ => {
            return Err(Error::new(
                ErrorKind::Assertion,
                format!(
                    "unknown status keyword {} in marked section",
                    py_repr(&raw[i + 3..j])
                ),
            ))
        }
    };
    Ok(find_marked_close(raw, i + 3, double).map_or(-1, |(_, end)| end as isize))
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

/// Python `re.IGNORECASE` equality of one character with a lower-case ASCII letter.
fn ci_eq(c: char, lower: u8) -> bool {
    c.to_ascii_lowercase() == lower as char
        || (lower == b's' && c == '\u{17f}')
        || (lower == b'i' && (c == '\u{130}' || c == '\u{131}'))
        || (lower == b'k' && c == '\u{212a}')
}

/// Match `</\s*ELEM\s*>` (case-insensitive) at `p`.
fn cdata_end_at(raw: &str, p: usize, elem: &str) -> bool {
    let mut q = skip_space(raw, p + 2);
    for &l in elem.as_bytes() {
        match char_at(raw, q) {
            Some(c) if ci_eq(c, l) => q += c.len_utf8(),
            _ => return false,
        }
    }
    raw.as_bytes().get(skip_space(raw, q)) == Some(&b'>')
}

/// Search for the end tag that closes a `<script>`/`<style>` element from `i`.
pub fn find_cdata_end(raw: &str, i: usize, elem: &str) -> Option<usize> {
    let b = raw.as_bytes();
    let mut at = i;
    while let Some(off) = memchr::memmem::find(&b[at..], b"</") {
        let p = at + off;
        if cdata_end_at(raw, p, elem) {
            return Some(p);
        }
        at = p + 1;
    }
    None
}

/// `</\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\s*>` at `i`: (name start, name end, end).
fn match_endtag(raw: &str, i: usize) -> Option<(usize, usize, usize)> {
    let b = raw.as_bytes();
    let start = skip_space(raw, i + 2);
    if !b.get(start)?.is_ascii_alphabetic() {
        return None;
    }
    let name_end = start
        + 1
        + b[start + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b':' | b'_'))
            .count();
    let gt = skip_space(raw, name_end);
    (b.get(gt) == Some(&b'>')).then_some((start, name_end, gt + 1))
}

impl Tokenizer {
    /// `HTMLParser.parse_endtag`.
    pub(super) fn parse_endtag(
        &mut self,
        raw: &str,
        i: usize,
        sink: &mut dyn Sink,
    ) -> Result<isize> {
        let Some(off) = raw[i + 1..].find('>') else {
            return Ok(-1);
        };
        let gtpos = i + 1 + off + 1;
        let Some((start, name_end, _)) = match_endtag(raw, i) else {
            if self.cdata_elem.is_some() {
                sink.data(&raw[i..gtpos])?;
                return Ok(gtpos as isize);
            }
            let Some(name_end) = super::scan::tag_name_end(raw, i + 2) else {
                if raw[i..].starts_with("</>") {
                    return Ok((i + 3) as isize);
                }
                return Ok(parse_bogus_comment(raw, i));
            };
            let tag = raw[i + 2..name_end].to_lowercase();
            let after = super::scan::skip_space_or_lone_slash(raw, name_end);
            let gt = raw[after..].find('>').map(|o| after + o);
            sink.end_tag(&tag)?;
            return Ok(gt.map_or(0, |g| g as isize + 1));
        };
        let elem = raw[start..name_end].to_ascii_lowercase();
        if let Some(cdata) = &self.cdata_elem {
            if &elem != cdata {
                sink.data(&raw[i..gtpos])?;
                return Ok(gtpos as isize);
            }
        }
        sink.end_tag(&elem)?;
        self.cdata_elem = None;
        Ok(gtpos as isize)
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
    }
}
