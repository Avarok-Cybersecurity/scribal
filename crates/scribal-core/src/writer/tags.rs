//! Tag dispatch (`handle_tag`) and the block elements that need no state of their own.

use super::links::ImageForm;
use super::{attr, Force, Writer};
use crate::error::Result;
use crate::text::hn;
use crate::tokenizer::Attr;

impl Writer {
    /// Write the `[` of an anchor whose automatic-link form was still possible.
    pub(crate) fn open_pending_link(&mut self) {
        if self.maybe_automatic_link.take().is_some() {
            self.o("[", false, Force::No);
            self.empty_link = false;
        }
    }

    /// `HTML2Text.handle_tag(tag, attrs, start)` after any `tag_callback`.
    pub(crate) fn handle_tag(&mut self, tag: &str, attrs: &[Attr<'_>], start: bool) -> Result<()> {
        self.current_tag.clear();
        self.current_tag.push_str(tag);
        let gdoc = if self.s.google_doc {
            Some(self.gdoc_styles(tag, attrs, start))
        } else {
            None
        };
        if start
            && self.maybe_automatic_link.is_some()
            && !matches!(tag, "p" | "div" | "style" | "dl" | "dt")
            && (tag != "img" || self.s.ignore_images)
        {
            self.open_pending_link();
        }
        // Inside an open anchor, headings and paragraph breaks are dropped.
        let in_anchor = !self.astack.is_empty();
        let level = hn(tag);
        if level > 0 {
            if !in_anchor {
                self.heading(level, start);
            } else {
                self.heading_in_anchor(level, start);
            }
        }
        if matches!(tag, "p" | "div") && (gdoc.is_some() || !in_anchor) {
            self.paragraph(start, gdoc.as_ref());
        }
        match tag {
            "body" => self.quiet = 0,
            "head" | "style" | "script" => {
                self.quiet += if start { 1 } else { -1 };
                if tag == "style" {
                    self.style += if start { 1 } else { -1 };
                }
            }
            "blockquote" => self.blockquote_tag(start),
            "br" if start => {
                let br = if self.blockquote > 0 {
                    "  \n> "
                } else {
                    "  \n"
                };
                self.o(br, false, Force::No);
            }
            "hr" if start => {
                self.p();
                self.o("* * *", false, Force::No);
                self.p();
            }
            "em" | "i" | "u" | "strong" | "b" | "del" | "strike" | "s" => {
                self.emphasis_tag(tag, start);
            }
            _ => {}
        }
        if let Some(g) = gdoc.as_ref().filter(|_| level == 0 && !self.inheader) {
            self.gdoc_after(tag, start, g);
        }
        match tag {
            "code" | "tt" | "kbd" => self.code_tag(),
            "q" => {
                // Each q tag toggles: a stray end tag opens a quote.
                let mark = if self.quote {
                    self.s.close_quote.clone()
                } else {
                    self.s.open_quote.clone()
                };
                self.o(&mark, false, Force::No);
                self.quote = !self.quote;
            }
            "sup" | "sub" if self.s.include_sup_sub => {
                let t = format!("<{}{tag}>", if start { "" } else { "/" });
                self.o(&t, false, Force::No);
            }
            "abbr" => self.abbr_tag(attrs, start),
            "a" => self.anchor_tag(attrs, start)?,
            "img" if start => {
                if self.image(attrs)? == ImageForm::Html {
                    // The HTML form ends tag handling early: the list flag is kept.
                    return Ok(());
                }
            }
            "dl" if start => self.p(),
            "dt" if !start => self.pbr(),
            "dd" => {
                if start {
                    self.o("    ", false, Force::No);
                } else {
                    self.pbr();
                }
            }
            "ul" | "ol" => self.list_tag(tag, attrs, start, gdoc.as_ref())?,
            "li" => self.item_tag(attrs, start, gdoc.as_ref())?,
            "table" | "tr" | "td" | "th" => self.table_tag(tag, start)?,
            "pre" => self.pre_tag(start),
            _ => {}
        }
        // A heading end leaves the flag alone.
        let heading_end = level > 0 && !start;
        if !matches!(tag, "ul" | "ol") && !heading_end {
            self.last_was_list = false;
        }
        Ok(())
    }

    /// A heading opened inside a link. When the link's `[` is the last thing collected, it is
    /// taken back and written again after the heading marks (an `out` callback already has it,
    /// so then nothing happens).
    fn heading_in_anchor(&mut self, level: usize, start: bool) {
        self.inheader = start;
        if !start {
            self.p_p = 0;
            return;
        }
        let at = self.last_piece_start;
        if self.piece_ends.is_none() && self.out.get(at..) == Some("[") {
            self.out.truncate(at);
            self.space = false;
            self.o(&format!("{} ", "#".repeat(level)), false, Force::No);
            self.o("[", false, Force::No);
        }
    }

    fn heading(&mut self, level: usize, start: bool) {
        if start {
            self.inheader = true;
            self.p();
            self.o(&format!("{} ", "#".repeat(level)), false, Force::No);
        } else {
            self.inheader = false;
            self.p();
        }
    }

    fn paragraph(&mut self, start: bool, gdoc: Option<&super::gdoc::Styles>) {
        if let Some(g) = gdoc {
            if start && crate::text::css::get(&g.tag_style, "height").is_some() {
                self.p();
            } else {
                self.soft_br();
            }
        } else if !self.split_next_td {
            self.p();
        }
    }

    fn blockquote_tag(&mut self, start: bool) {
        if start {
            self.p();
            self.o("> ", false, Force::Yes);
            self.start = true;
            self.blockquote += 1;
        } else {
            self.blockquote -= 1;
            self.p();
        }
    }

    fn abbr_tag(&mut self, attrs: &[Attr<'_>], start: bool) {
        if start {
            self.abbr_title = attr(attrs, "title").flatten().map(str::to_owned);
            self.abbr_data = Some(String::new());
        } else {
            if let (Some(title), Some(data)) = (self.abbr_title.take(), self.abbr_data.take()) {
                match self.abbr_list.iter_mut().find(|(k, _)| *k == data) {
                    Some(slot) => slot.1 = title,
                    None => self.abbr_list.push((data, title)),
                }
            }
            self.abbr_data = None;
        }
    }
}
