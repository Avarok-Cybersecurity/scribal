//! Start tags: `HTMLParser.parse_starttag` and `check_for_whole_start_tag`, with
//! `tagfind_tolerant`, `attrfind_tolerant` and the attribute-value unescaping written out by hand.

use super::locate::{locate_starttag_end, locate_tag_end};
use super::scan::{
    attr_name_end, attr_value, skip_tag_name, skip_ws_or_lone_slash, Lexis, LEGACY, WHATWG,
};
use super::{Attr, Cdata, RawText, Sink, Tokenizer};
use crate::error::Result;
use crate::text::chars::strip;
use crate::text::entities::{html5, unescape};
use std::borrow::Cow;

/// Legacy end offset of a complete start tag at `i`, or -1 when it may continue in later input.
fn check_for_whole_start_tag(raw: &str, i: usize, comma: bool) -> isize {
    let j = locate_starttag_end(raw, i, comma);
    let b = raw.as_bytes();
    match b.get(j) {
        Some(b'>') => (j + 1) as isize,
        Some(b'/') => {
            if raw[j..].starts_with("/>") {
                (j + 2) as isize
            } else {
                -1
            }
        }
        None => -1,
        Some(c) if c.is_ascii_alphabetic() || *c == b'=' || *c == b'/' => -1,
        Some(_) => {
            if j > i {
                j as isize
            } else {
                (i + 1) as isize
            }
        }
    }
}

fn lower(s: &str) -> Cow<'_, str> {
    if s.is_ascii() {
        if s.bytes().any(|c| c.is_ascii_uppercase()) {
            Cow::Owned(s.to_ascii_lowercase())
        } else {
            Cow::Borrowed(s)
        }
    } else {
        Cow::Owned(s.to_lowercase())
    }
}

/// `attr_charref` at `p` (`&(#[0-9]+|#[xX][0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*)[;=]?`): its end.
fn attr_charref_end(v: &str, p: usize) -> Option<usize> {
    let b = v.as_bytes();
    let run =
        |from: usize, ok: fn(&u8) -> bool| from + b[from..].iter().take_while(|c| ok(c)).count();
    let end = match b.get(p + 1)? {
        b'#' => {
            let digits = run(p + 2, u8::is_ascii_digit);
            if digits > p + 2 {
                digits
            } else if matches!(b.get(p + 2), Some(b'x' | b'X')) {
                Some(run(p + 3, u8::is_ascii_hexdigit)).filter(|&e| e > p + 3)?
            } else {
                return None;
            }
        }
        c if c.is_ascii_alphabetic() => run(p + 2, u8::is_ascii_alphanumeric),
        _ => return None,
    };
    Some(end + usize::from(matches!(b.get(end), Some(b';' | b'='))))
}

/// `_unescape_attrvalue` (3.13.4 on): numeric references are unescaped, named ones only when the
/// whole reference is an `html5` key and is not followed by `=`.
fn unescape_attr_html5(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut done = 0;
    let mut at = 0;
    while let Some(off) = v[at..].find('&') {
        let p = at + off;
        let Some(end) = attr_charref_end(v, p) else {
            at = p + 1;
            continue;
        };
        let r = &v[p..end];
        out.push_str(&v[done..p]);
        if r.as_bytes()[1] == b'#' {
            out.push_str(&unescape(r));
        } else {
            match html5(&r[1..]).filter(|_| !r.ends_with('=')) {
                Some(s) => out.push_str(s),
                None => out.push_str(r),
            }
        }
        done = end;
        at = end;
    }
    out.push_str(&v[done..]);
    out
}

fn attr_value_text(raw: &str, span: (usize, usize), html5_refs: bool) -> Cow<'_, str> {
    let mut v = &raw[span.0..span.1];
    let q = v.as_bytes().first().copied();
    if v.len() >= 2 && matches!(q, Some(b'\'' | b'"')) && v.as_bytes()[v.len() - 1] == q.unwrap() {
        v = &v[1..v.len() - 1];
    } else if v.len() == 1 && matches!(q, Some(b'\'' | b'"')) {
        v = "";
    }
    match (v.contains('&'), html5_refs) {
        (false, _) => Cow::Borrowed(v),
        (true, true) => Cow::Owned(unescape_attr_html5(v)),
        (true, false) => Cow::Owned(unescape(v)),
    }
}

/// `tagfind_tolerant` and the `attrfind_tolerant` loop of `parse_starttag` up to `endpos`:
/// the lower-cased tag, its attributes, and where the loop stopped.
fn scan_attrs<L: Lexis>(
    raw: &str,
    i: usize,
    endpos: usize,
    html5_refs: bool,
    lx: L,
) -> (Cow<'_, str>, Vec<Attr<'_>>, usize) {
    let name_end = skip_tag_name(raw, i + 2, lx);
    let tag = lower(&raw[i + 1..name_end]);
    let mut k = skip_ws_or_lone_slash(raw, name_end, lx);
    let mut attrs: Vec<Attr<'_>> = Vec::new();
    while k < endpos {
        let Some(name_end) = attr_name_end(raw, k, lx) else {
            break;
        };
        let name = lower(&raw[k..name_end]);
        let mut m = name_end;
        let value = match attr_value(raw, name_end, lx) {
            Some((end, span)) => {
                m = end;
                Some(attr_value_text(raw, span, html5_refs))
            }
            None => None,
        };
        attrs.push((name, value));
        k = skip_ws_or_lone_slash(raw, m, lx);
    }
    (tag, attrs, k)
}

impl Tokenizer {
    /// `HTMLParser.parse_starttag`: returns the end offset, or -1 when incomplete.
    pub(super) fn parse_starttag(
        &mut self,
        raw: &str,
        i: usize,
        sink: &mut dyn Sink,
    ) -> Result<isize> {
        let f = self.features;
        let (endpos, (tag, attrs, k)) = if f.whatwg_tags {
            match locate_tag_end(raw, i + 1) {
                Some(end) => (end, scan_attrs(raw, i, end, f.html5_attr_refs, WHATWG)),
                None => return Ok(-1),
            }
        } else {
            match check_for_whole_start_tag(raw, i, f.comma_after_value) {
                end if end < 0 => return Ok(end),
                end => {
                    let end = end as usize;
                    (end, scan_attrs(raw, i, end, f.html5_attr_refs, LEGACY))
                }
            }
        };
        let end = strip(&raw[k.min(endpos)..endpos]);
        if end != ">" && end != "/>" {
            sink.data(&raw[i..endpos])?;
            return Ok(endpos as isize);
        }
        sink.start_tag(&tag, &attrs)?;
        if end.ends_with("/>") {
            sink.end_tag(&tag)?;
        } else if let Some(kind) = self.raw_text_kind(&tag) {
            self.cdata = Some(Cdata {
                elem: tag.into_owned(),
                kind,
            });
        }
        Ok(endpos as isize)
    }

    /// Whether the start tag `tag` enters raw-text mode (`set_cdata_mode`), and how.
    fn raw_text_kind(&self, tag: &str) -> Option<RawText> {
        let f = self.features;
        let raw = matches!(tag, "script" | "style")
            || (f.more_raw_text && matches!(tag, "xmp" | "iframe" | "noembed" | "noframes"));
        match tag {
            _ if !f.whatwg_tags => raw.then_some(RawText::Legacy),
            "plaintext" if f.more_raw_text => Some(RawText::Plaintext),
            _ if raw => Some(RawText::Raw),
            "textarea" | "title" => Some(RawText::Escapable),
            _ => None,
        }
    }
}
