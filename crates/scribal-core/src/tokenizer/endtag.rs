//! End tags (`HTMLParser.parse_endtag`, legacy and WHATWG) and the searches that find where a
//! raw-text element (`script`, `style`, ...) ends.

use super::locate::locate_tag_end;
use super::markup::parse_bogus_comment;
use super::scan::WHATWG;
use super::scan::{char_at, skip_tag_name, skip_ws, skip_ws_or_lone_slash, tag_name_end, LEGACY};
use super::{RawText, Sink, Tokenizer};
use crate::error::Result;

/// Python `re.IGNORECASE` equality of one character with a lower-case ASCII letter.
fn ci_eq(c: char, lower: u8) -> bool {
    c.to_ascii_lowercase() == lower as char
        || (lower == b's' && c == '\u{17f}')
        || (lower == b'i' && (c == '\u{130}' || c == '\u{131}'))
        || (lower == b'k' && c == '\u{212a}')
}

/// Legacy: `</\s*ELEM\s*>` (case-insensitive, Unicode) at `p`.
fn legacy_end_at(raw: &str, p: usize, elem: &str) -> bool {
    let mut q = skip_ws(raw, p + 2, LEGACY);
    for &l in elem.as_bytes() {
        match char_at(raw, q) {
            Some(c) if ci_eq(c, l) => q += c.len_utf8(),
            _ => return false,
        }
    }
    raw.as_bytes().get(skip_ws(raw, q, LEGACY)) == Some(&b'>')
}

/// WHATWG: `</ELEM(?=[\t\n\r\f />])` (case-insensitive, ASCII) at `p`.
fn whatwg_end_at(raw: &str, p: usize, elem: &str) -> bool {
    let b = raw.as_bytes();
    let name = p + 2..p + 2 + elem.len();
    b.get(name.clone())
        .is_some_and(|n| n.eq_ignore_ascii_case(elem.as_bytes()))
        && matches!(
            b.get(name.end),
            Some(b'\t' | b'\n' | b'\r' | b'\x0c' | b' ' | b'/' | b'>')
        )
}

/// The next offset from `i` where the raw-text element `elem` may end (or, when escapable, where
/// a reference starts): the search `set_cdata_mode` compiles.
pub fn find_raw_text_end(raw: &str, i: usize, elem: &str, kind: RawText) -> Option<usize> {
    let b = raw.as_bytes();
    let end_tag = || {
        let mut at = i;
        while let Some(off) = memchr::memmem::find(&b[at..], b"</") {
            let p = at + off;
            let found = match kind {
                RawText::Legacy => legacy_end_at(raw, p, elem),
                _ => whatwg_end_at(raw, p, elem),
            };
            if found {
                return Some(p);
            }
            at = p + 1;
        }
        None
    };
    match kind {
        RawText::Plaintext => Some(raw.len()),
        RawText::Escapable => {
            let amp = memchr::memchr(b'&', &b[i..]).map(|o| i + o);
            match (amp, end_tag()) {
                (Some(a), Some(e)) => Some(a.min(e)),
                (a, e) => a.or(e),
            }
        }
        RawText::Legacy | RawText::Raw => end_tag(),
    }
}

/// `</\s*([a-zA-Z][-.a-zA-Z0-9:_]*)\s*>` at `i`: (name start, name end).
fn match_endtag(raw: &str, i: usize) -> Option<(usize, usize)> {
    let b = raw.as_bytes();
    let start = skip_ws(raw, i + 2, LEGACY);
    if !b.get(start)?.is_ascii_alphabetic() {
        return None;
    }
    let name_end = start
        + 1
        + b[start + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'.' | b':' | b'_'))
            .count();
    let gt = skip_ws(raw, name_end, LEGACY);
    (b.get(gt) == Some(&b'>')).then_some((start, name_end))
}

impl Tokenizer {
    /// `HTMLParser.parse_endtag`.
    pub(super) fn parse_endtag(
        &mut self,
        raw: &str,
        i: usize,
        sink: &mut dyn Sink,
    ) -> Result<isize> {
        if self.features.whatwg_tags {
            return self.parse_endtag_whatwg(raw, i, sink);
        }
        let Some(off) = raw[i + 1..].find('>') else {
            return Ok(-1);
        };
        let gtpos = i + 1 + off + 1;
        let Some((start, name_end)) = match_endtag(raw, i) else {
            if self.cdata.is_some() {
                sink.data(&raw[i..gtpos])?;
                return Ok(gtpos as isize);
            }
            let Some(name_end) = tag_name_end(raw, i + 2, LEGACY) else {
                if raw[i..].starts_with("</>") {
                    return Ok((i + 3) as isize);
                }
                return Ok(parse_bogus_comment(raw, i));
            };
            let tag = raw[i + 2..name_end].to_lowercase();
            let after = skip_ws_or_lone_slash(raw, name_end, LEGACY);
            let gt = raw[after..].find('>').map(|o| after + o);
            sink.end_tag(&tag)?;
            return Ok(gt.map_or(0, |g| g as isize + 1));
        };
        let elem = raw[start..name_end].to_ascii_lowercase();
        if let Some(cdata) = &self.cdata {
            if elem != cdata.elem {
                sink.data(&raw[i..gtpos])?;
                return Ok(gtpos as isize);
            }
        }
        sink.end_tag(&elem)?;
        self.cdata = None;
        Ok(gtpos as isize)
    }

    fn parse_endtag_whatwg(&mut self, raw: &str, i: usize, sink: &mut dyn Sink) -> Result<isize> {
        if !raw[i + 2..].contains('>') {
            return Ok(-1);
        }
        let b = raw.as_bytes();
        if !b.get(i + 2).is_some_and(u8::is_ascii_alphabetic) {
            if b.get(i + 2) == Some(&b'>') {
                return Ok((i + 3) as isize);
            }
            return Ok(parse_bogus_comment(raw, i));
        }
        let Some(end) = locate_tag_end(raw, i + 2) else {
            return Ok(-1);
        };
        let name_end = skip_tag_name(raw, i + 3, WHATWG);
        sink.end_tag(&raw[i + 2..name_end].to_lowercase())?;
        self.cdata = None;
        Ok(end as isize)
    }
}
