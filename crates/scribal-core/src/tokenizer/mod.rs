//! A port of CPython's `html.parser.HTMLParser` tokenizer (PSF-2.0, see THIRD-PARTY-NOTICES.md)
//! with `convert_charrefs=False`: entity and character references reach the sink as separate
//! events, exactly where CPython would report them. `Revision` selects which CPython release's
//! parser is reproduced.

mod endtag;
mod goahead;
mod locate;
mod markup;
pub mod revision;
mod scan;
mod starttag;

pub use revision::{Features, MarkedSections, Revision};

use crate::error::Result;
use std::borrow::Cow;

/// One attribute: lower-cased name and, when present, the unescaped value.
pub type Attr<'a> = (Cow<'a, str>, Option<Cow<'a, str>>);

/// Receives tokenizer events, in document order.
pub trait Sink {
    fn start_tag(&mut self, tag: &str, attrs: &[Attr<'_>]) -> Result<()>;
    fn end_tag(&mut self, tag: &str) -> Result<()>;
    fn data(&mut self, text: &str) -> Result<()>;
    fn charref(&mut self, name: &str) -> Result<()>;
    fn entityref(&mut self, name: &str) -> Result<()>;
}

/// How a raw-text element's content is scanned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RawText {
    /// Until `</\s*elem\s*>`, case-insensitively (before the WHATWG scanning).
    Legacy,
    /// Until `</elem` followed by whitespace, `/` or `>`.
    Raw,
    /// As `Raw`, with references reported (`title`, `textarea`).
    Escapable,
    /// To the end of the input (`plaintext`).
    Plaintext,
}

/// The raw-text element the tokenizer is inside (`HTMLParser.cdata_elem`).
#[derive(Debug)]
struct Cdata {
    elem: String,
    kind: RawText,
}

/// Input `feed` held back without parsing (3.13.15's deferred feed).
#[derive(Debug, Default)]
struct Pending {
    text: String,
    /// Length of `text` in code points, as Python counts it.
    len: usize,
    /// Parse only once at least this many code points are waiting.
    threshold: usize,
}

/// Tokenizer state that survives between `feed` calls.
#[derive(Debug)]
pub struct Tokenizer {
    features: Features,
    rawdata: String,
    cdata: Option<Cdata>,
    pending: Pending,
}

impl Tokenizer {
    pub fn new(revision: Revision) -> Self {
        Tokenizer {
            features: revision.features(),
            rawdata: String::new(),
            cdata: None,
            pending: Pending {
                threshold: 1,
                ..Pending::default()
            },
        }
    }

    /// `HTMLParser.feed`: append `data` and process as much as is unambiguous.
    pub fn feed(&mut self, data: &str, sink: &mut dyn Sink) -> Result<()> {
        if !self.features.deferred_feed {
            return self.run(data, false, sink).map(drop);
        }
        self.pending.len += data.chars().count();
        if self.pending.len < self.pending.threshold {
            self.pending.text.push_str(data);
            return Ok(());
        }
        self.pending.len = 0;
        let consumed = if self.pending.text.is_empty() {
            self.run(data, false, sink)?
        } else {
            let mut text = std::mem::take(&mut self.pending.text);
            text.push_str(data);
            self.run(&text, false, sink)?
        };
        self.pending.threshold = if consumed > 0 {
            1
        } else {
            self.rawdata.chars().count()
        };
        Ok(())
    }

    /// `HTMLParser.close`: process everything still buffered, as if followed by EOF.
    pub fn close(&mut self, sink: &mut dyn Sink) -> Result<()> {
        let held = std::mem::take(&mut self.pending);
        self.pending.threshold = held.threshold;
        self.run(&held.text, true, sink).map(drop)
    }

    /// Append `data`, run `goahead`, keep what it left; returns how many bytes it consumed.
    fn run(&mut self, data: &str, end: bool, sink: &mut dyn Sink) -> Result<usize> {
        let i = if self.rawdata.is_empty() {
            let i = self.goahead(data, end, sink)?;
            self.rawdata = data[i..].to_owned();
            i
        } else {
            let mut raw = std::mem::take(&mut self.rawdata);
            raw.push_str(data);
            let i = self.goahead(&raw, end, sink)?;
            raw.drain(..i);
            self.rawdata = raw;
            i
        };
        Ok(i)
    }

    /// Where the next `<`/`&` (or, in raw-text mode, the closing tag) starts.
    fn interesting(&self, raw: &str, i: usize) -> Option<usize> {
        match &self.cdata {
            None => memchr::memchr2(b'<', b'&', &raw.as_bytes()[i..]).map(|o| i + o),
            Some(c) => endtag::find_raw_text_end(raw, i, &c.elem, c.kind),
        }
    }
}
