//! A port of CPython 3.13.3's `html.parser.HTMLParser` tokenizer (PSF-2.0, see
//! THIRD-PARTY-NOTICES.md) with `convert_charrefs=False`: entity and character references
//! reach the sink as separate events, exactly where CPython would report them.

mod markup;
pub mod scan;
mod starttag;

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

/// Tokenizer state that survives between `feed` calls.
#[derive(Debug, Default)]
pub struct Tokenizer {
    rawdata: String,
    cdata_elem: Option<String>,
}

impl Tokenizer {
    pub fn new() -> Self {
        Self::default()
    }

    /// `HTMLParser.feed`: append `data` and process as much as is unambiguous.
    pub fn feed(&mut self, data: &str, sink: &mut dyn Sink) -> Result<()> {
        self.run(data, false, sink)
    }

    /// `HTMLParser.close`: process everything still buffered, as if followed by EOF.
    pub fn close(&mut self, sink: &mut dyn Sink) -> Result<()> {
        self.run("", true, sink)
    }

    fn run(&mut self, data: &str, end: bool, sink: &mut dyn Sink) -> Result<()> {
        if self.rawdata.is_empty() {
            let i = self.goahead(data, end, sink)?;
            self.rawdata = data[i..].to_owned();
        } else {
            let mut raw = std::mem::take(&mut self.rawdata);
            raw.push_str(data);
            let i = self.goahead(&raw, end, sink)?;
            raw.drain(..i);
            self.rawdata = raw;
        }
        Ok(())
    }

    /// Where the next `<`/`&` (or, in CDATA mode, the closing tag) starts.
    fn interesting(&self, raw: &str, i: usize) -> Option<usize> {
        match &self.cdata_elem {
            None => memchr::memchr2(b'<', b'&', &raw.as_bytes()[i..]).map(|o| i + o),
            Some(elem) => markup::find_cdata_end(raw, i, elem),
        }
    }

    fn goahead(&mut self, raw: &str, end: bool, sink: &mut dyn Sink) -> Result<usize> {
        let b = raw.as_bytes();
        let n = raw.len();
        let mut i = 0;
        while i < n {
            let j = match self.interesting(raw, i) {
                Some(j) => j,
                None if self.cdata_elem.is_some() => break,
                None => n,
            };
            if i < j {
                sink.data(&raw[i..j])?;
            }
            i = j;
            if i == n {
                break;
            }
            if b[i] == b'<' {
                let k = if b.get(i + 1).is_some_and(u8::is_ascii_alphabetic) {
                    self.parse_starttag(raw, i, sink)?
                } else if raw[i..].starts_with("</") {
                    self.parse_endtag(raw, i, sink)?
                } else if raw[i..].starts_with("<!--") {
                    markup::parse_comment(raw, i)
                } else if raw[i..].starts_with("<?") {
                    markup::parse_pi(raw, i)
                } else if raw[i..].starts_with("<!") {
                    markup::parse_html_declaration(raw, i)?
                } else if i + 1 < n {
                    sink.data("<")?;
                    (i + 1) as isize
                } else {
                    break;
                };
                if k < 0 {
                    if !end {
                        break;
                    }
                    let k = match raw[i + 1..].find('>') {
                        Some(off) => i + 1 + off + 1,
                        None => raw[i + 1..].find('<').map_or(i + 1, |off| i + 1 + off),
                    };
                    sink.data(&raw[i..k])?;
                    i = k;
                } else {
                    i = k as usize;
                }
            } else if raw[i..].starts_with("&#") {
                match markup::match_charref(raw, i) {
                    Some((name_end, k)) => {
                        sink.charref(&raw[i + 2..name_end])?;
                        i = k;
                    }
                    None => {
                        if raw[i..].contains(';') {
                            sink.data(&raw[i..i + 2])?;
                            i += 2;
                        }
                        break;
                    }
                }
            } else {
                if let Some((name_end, k)) = markup::match_entityref(raw, i) {
                    sink.entityref(&raw[i + 1..name_end])?;
                    i = k;
                    continue;
                }
                if b.get(i + 1)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'#')
                {
                    if end && i + 2 == n {
                        i += 1;
                    }
                    break;
                } else if i + 1 < n {
                    sink.data("&")?;
                    i += 1;
                } else {
                    break;
                }
            }
        }
        if end && i < n && self.cdata_elem.is_none() {
            sink.data(&raw[i..n])?;
            i = n;
        }
        Ok(i)
    }
}
