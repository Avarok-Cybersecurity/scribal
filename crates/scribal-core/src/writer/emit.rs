//! The single output routine (`o`): pending paragraph breaks, the deferred space, blockquote
//! and `<pre>` prefixes, and the end-of-document reference and abbreviation blocks.

use super::{Writer, NBSP_PLACEHOLDER};
use crate::text::chars::collapse_space;

/// The `force` argument of `o`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Force {
    No,
    Yes,
    End,
}

impl Writer {
    /// Append one raw piece to the output.
    pub(crate) fn out(&mut self, s: &str) {
        self.last_piece_start = self.out.len();
        self.out.push_str(s);
        // Only html2text's own collector tracks the last newline; with an `out` callback the
        // flag keeps its initial value, so a pending space is always written.
        if let Some(ends) = &mut self.piece_ends {
            ends.push(self.out.len());
        } else if let Some(c) = s.as_bytes().last() {
            self.last_was_nl = *c == b'\n';
        }
    }

    /// Request a paragraph break.
    pub(crate) fn p(&mut self) {
        self.p_p = if self.s.single_line_break { 1 } else { 2 };
    }

    /// Request a line break, unless a break is already pending.
    pub(crate) fn pbr(&mut self) {
        if self.p_p == 0 {
            self.p_p = 1;
        }
    }

    /// Request a Markdown hard break (two spaces, then a newline).
    pub(crate) fn soft_br(&mut self) {
        self.pbr();
        self.br_toggle = true;
    }

    fn quote_prefix(&self, data: &str, force: Force) -> String {
        let mut bq = ">".repeat(self.blockquote.max(0) as usize);
        if self.blockquote != 0 && !(force != Force::No && data.starts_with('>')) {
            bq.push(' ');
        }
        bq
    }

    /// `HTML2Text.o(data, puredata, force)`.
    pub(crate) fn o(&mut self, data: &str, puredata: bool, force: Force) {
        if let Some(ad) = &mut self.abbr_data {
            ad.push_str(data);
        }
        if self.quiet != 0 {
            return;
        }
        let mut data = std::borrow::Cow::Borrowed(data);
        if self.s.google_doc {
            let lstripped = crate::text::chars::lstrip(&data);
            let empty = lstripped.is_empty();
            if self.drop_white_space != 0 && !(self.pre || self.code) {
                data = std::borrow::Cow::Owned(lstripped.to_owned());
            }
            if !empty {
                self.drop_white_space = 0;
            }
        }
        if puredata && !self.pre {
            let mut collapsed = String::with_capacity(data.len());
            collapse_space(&data, &mut collapsed);
            if let Some(rest) = collapsed.strip_prefix(' ') {
                self.space = true;
                collapsed = rest.to_owned();
            }
            data = std::borrow::Cow::Owned(collapsed);
        }
        if data.is_empty() && force == Force::No {
            return;
        }
        let opening = std::mem::take(&mut self.startpre);
        if opening {
            let newline_first = data.starts_with('\n') || data.starts_with("\r\n");
            if self.lists.is_empty() || self.s.backquote_code_style {
                if !newline_first {
                    data = std::borrow::Cow::Owned(format!("\n{data}"));
                }
            } else {
                // Inside a list the block's first write loses any leading run of newlines and
                // characters of the line prefix (quote marks and indent spaces) while in pre.
                let prefix = if self.pre {
                    self.quote_prefix(&data, force) + &self.pre_line_indent()
                } else {
                    String::new()
                };
                let rest = data.trim_start_matches(|c: char| c == '\n' || prefix.contains(c));
                if rest.len() != data.len() {
                    data = std::borrow::Cow::Owned(rest.to_owned());
                }
            }
        }
        // The first write after `<pre>` decides the quote prefix as if it began with the
        // newline that opens the block, even inside a list, where that newline is dropped.
        let mut bq = self.quote_prefix(if opening { "\n" } else { &data }, force);
        if self.pre {
            bq.push_str(&self.pre_line_indent());
            self.pre_prefix.clone_from(&bq);
        }
        if opening {
            if self.s.mark_code {
                self.out("\n[code]");
                self.p_p = 0;
            }
            if self.s.backquote_code_style {
                // Both fences use the prefix of the last write inside a pre block.
                let fence = format!("\n{}```", self.pre_prefix);
                self.out(&fence);
                self.p_p = 0;
            }
        }
        if self.pre && data.contains('\n') {
            data = std::borrow::Cow::Owned(data.replace('\n', &format!("\n{bq}")));
        }
        if self.start {
            self.space = false;
            self.p_p = 0;
            self.start = false;
        }
        if force == Force::End {
            self.p_p = 0;
            self.out("\n");
            self.space = false;
        }
        let paragraph_break = self.p_p == 2;
        if self.p_p > 0 {
            let unit = format!("{}\n{bq}", if self.br_toggle { "  " } else { "" });
            let piece = unit.repeat(self.p_p as usize);
            self.out(&piece);
            self.space = false;
            self.br_toggle = false;
        }
        if self.space {
            if !self.last_was_nl {
                self.out(" ");
            }
            self.space = false;
        }
        if !self.refs.is_empty()
            && ((paragraph_break && self.s.links_each_paragraph) || force == Force::End)
        {
            self.write_refs(force == Force::End);
        }
        if !self.abbr_list.is_empty() && force == Force::End {
            for i in 0..self.abbr_list.len() {
                let line = format!("  *[{}]: {}\n", self.abbr_list[i].0, self.abbr_list[i].1);
                self.out(&line);
            }
        }
        self.p_p = 0;
        self.out(&data);
        self.outcount += 1;
    }

    /// Close the parser's output: flush what is pending and take the raw text.
    /// The end-of-document flush: trailing newline, pending references and abbreviations.
    pub(crate) fn finish_flush(&mut self) {
        self.pbr();
        self.o("", false, Force::End);
        self.start = true;
    }

    pub(crate) fn finish_output(&mut self) -> String {
        self.finish_flush();
        let mut text = std::mem::take(&mut self.out);
        if memchr::memmem::find(text.as_bytes(), NBSP_PLACEHOLDER.as_bytes()).is_some() {
            let nbsp = if self.s.unicode_snob { "\u{a0}" } else { " " };
            text = text.replace(NBSP_PLACEHOLDER, nbsp);
        }
        text
    }
}
