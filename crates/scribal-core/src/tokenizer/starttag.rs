//! Start tags: `HTMLParser.parse_starttag` and `check_for_whole_start_tag` from CPython
//! 3.13.3, with `tagfind_tolerant` and `attrfind_tolerant` written out by hand.

use super::scan::{
    attr_name_end, attr_value, locate_starttag_end, skip_space_or_lone_slash, skip_tag_name,
};
use super::{Attr, Sink, Tokenizer};
use crate::error::Result;
use crate::text::chars::strip;
use crate::text::entities::unescape;
use std::borrow::Cow;

/// End offset of a complete start tag at `i`, or -1 when it may continue in later input.
fn check_for_whole_start_tag(raw: &str, i: usize) -> isize {
    let j = locate_starttag_end(raw, i);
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

fn attr_value_text(raw: &str, span: (usize, usize)) -> Cow<'_, str> {
    let mut v = &raw[span.0..span.1];
    let q = v.as_bytes().first().copied();
    if v.len() >= 2 && matches!(q, Some(b'\'' | b'"')) && v.as_bytes()[v.len() - 1] == q.unwrap() {
        v = &v[1..v.len() - 1];
    } else if v.len() == 1 && matches!(q, Some(b'\'' | b'"')) {
        v = "";
    }
    if v.contains('&') {
        Cow::Owned(unescape(v))
    } else {
        Cow::Borrowed(v)
    }
}

impl Tokenizer {
    /// `HTMLParser.parse_starttag`: returns the end offset, or -1 when incomplete.
    pub(super) fn parse_starttag(
        &mut self,
        raw: &str,
        i: usize,
        sink: &mut dyn Sink,
    ) -> Result<isize> {
        let endpos = check_for_whole_start_tag(raw, i);
        if endpos < 0 {
            return Ok(endpos);
        }
        let endpos = endpos as usize;
        let name_end = skip_tag_name(raw, i + 2);
        let tag = lower(&raw[i + 1..name_end]);
        let mut k = skip_space_or_lone_slash(raw, name_end);
        let mut attrs: Vec<Attr<'_>> = Vec::new();
        while k < endpos {
            let Some(name_end) = attr_name_end(raw, k) else {
                break;
            };
            let name = lower(&raw[k..name_end]);
            let mut m = name_end;
            let value = match attr_value(raw, name_end) {
                Some((end, span)) => {
                    m = end;
                    Some(attr_value_text(raw, span))
                }
                None => None,
            };
            attrs.push((name, value));
            k = skip_space_or_lone_slash(raw, m);
        }
        let end = strip(&raw[k.min(endpos)..endpos]);
        if end != ">" && end != "/>" {
            sink.data(&raw[i..endpos])?;
            return Ok(endpos as isize);
        }
        if end.ends_with("/>") {
            sink.start_tag(&tag, &attrs)?;
            sink.end_tag(&tag)?;
        } else {
            sink.start_tag(&tag, &attrs)?;
            if tag == "script" || tag == "style" {
                self.cdata_elem = Some(tag.into_owned());
            }
        }
        Ok(endpos as isize)
    }
}
