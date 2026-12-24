//! `HTMLParser.goahead`: the main loop, split into its markup and reference branches.

use super::markup::{
    incomplete_charref, match_charref, match_entityref, parse_comment, parse_html_declaration,
    parse_pi,
};
use super::{Sink, Tokenizer};
use crate::error::Result;

/// What a branch of the loop did: resume at an offset, or stop the loop there.
enum Step {
    Go(usize),
    Stop(usize),
}

impl Tokenizer {
    /// Process `raw` from the start; returns how far it got (the rest waits for more input).
    pub(super) fn goahead(&mut self, raw: &str, end: bool, sink: &mut dyn Sink) -> Result<usize> {
        let n = raw.len();
        let mut i = 0;
        while i < n {
            let j = match self.interesting(raw, i) {
                Some(j) => j,
                None if self.cdata.is_some() => break,
                None => n,
            };
            if i < j {
                sink.data(&raw[i..j])?;
            }
            i = j;
            if i == n {
                break;
            }
            let step = if raw.as_bytes()[i] == b'<' {
                self.markup(raw, i, end, sink)?
            } else if raw[i..].starts_with("&#") {
                self.charref(raw, i, end, sink)?
            } else {
                self.entityref(raw, i, end, sink)?
            };
            match step {
                Step::Go(k) => i = k,
                Step::Stop(k) => {
                    i = k;
                    break;
                }
            }
        }
        if end && i < n && (self.features.flush_in_cdata || self.cdata.is_none()) {
            sink.data(&raw[i..n])?;
            i = n;
        }
        Ok(i)
    }

    fn markup(&mut self, raw: &str, i: usize, end: bool, sink: &mut dyn Sink) -> Result<Step> {
        let f = self.features;
        let n = raw.len();
        let rest = &raw[i..];
        let k = if raw
            .as_bytes()
            .get(i + 1)
            .is_some_and(u8::is_ascii_alphabetic)
        {
            self.parse_starttag(raw, i, sink)?
        } else if rest.starts_with("</") {
            self.parse_endtag(raw, i, sink)?
        } else if rest.starts_with("<!--") {
            parse_comment(raw, i, f)
        } else if rest.starts_with("<?") {
            parse_pi(raw, i)
        } else if rest.starts_with("<!") {
            parse_html_declaration(raw, i, f)?
        } else if i + 1 < n || (end && f.whatwg_tags) {
            sink.data("<")?;
            (i + 1) as isize
        } else {
            return Ok(Step::Stop(i));
        };
        if k >= 0 {
            return Ok(Step::Go(k as usize));
        }
        if !end {
            return Ok(Step::Stop(i));
        }
        if f.whatwg_tags {
            // Unterminated markup at EOF: a lone `</` is text; anything else is dropped.
            if rest == "</" {
                sink.data("</")?;
            }
            return Ok(Step::Go(n));
        }
        let k = match raw[i + 1..].find('>') {
            Some(off) => i + 1 + off + 1,
            None => raw[i + 1..].find('<').map_or(i + 1, |off| i + 1 + off),
        };
        sink.data(&raw[i..k])?;
        Ok(Step::Go(k))
    }

    /// The `&#` branch.
    fn charref(&mut self, raw: &str, i: usize, end: bool, sink: &mut dyn Sink) -> Result<Step> {
        if let Some((name_end, k)) = match_charref(raw, i) {
            sink.charref(&raw[i + 2..name_end])?;
            return Ok(Step::Go(k));
        }
        if !self.features.refs_at_eof {
            if raw[i..].contains(';') {
                sink.data(&raw[i..i + 2])?;
                return Ok(Step::Stop(i + 2));
            }
            return Ok(Step::Stop(i));
        }
        if incomplete_charref(raw, i) {
            if end {
                sink.charref(&raw[i + 2..])?;
                return Ok(Step::Stop(raw.len()));
            }
            return Ok(Step::Stop(i));
        }
        // `i + 3 < n`, counted in code points: at least two characters follow `&#`.
        if raw[i + 2..].chars().nth(1).is_some() {
            sink.data("&#")?;
            return Ok(Step::Go(i + 2));
        }
        Ok(Step::Stop(i))
    }

    /// The `&` branch (not `&#`).
    fn entityref(&mut self, raw: &str, i: usize, end: bool, sink: &mut dyn Sink) -> Result<Step> {
        if let Some((name_end, k)) = match_entityref(raw, i) {
            sink.entityref(&raw[i + 1..name_end])?;
            return Ok(Step::Go(k));
        }
        let b = raw.as_bytes();
        let n = raw.len();
        if b.get(i + 1)
            .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'#')
        {
            if self.features.refs_at_eof {
                if end {
                    sink.entityref(&raw[i + 1..])?;
                    return Ok(Step::Stop(n));
                }
                return Ok(Step::Stop(i));
            }
            return Ok(Step::Stop(if end && i + 2 == n { i + 1 } else { i }));
        }
        if i + 1 < n {
            sink.data("&")?;
            return Ok(Step::Go(i + 1));
        }
        Ok(Step::Stop(i))
    }
}
