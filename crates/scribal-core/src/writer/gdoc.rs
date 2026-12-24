//! google_doc mode: CSS from `<style>` and `class`/`style` attributes drives emphasis,
//! paragraph spacing and list nesting.

use super::{Force, StyledTag, Writer};
use crate::text::css::{element_style, google_fixed_width_font, google_text_emphasis, Props};
use crate::tokenizer::Attr;

const BOLD_TEXT_STYLE_VALUES: &[&str] = &["bold", "700", "800", "900"];

/// The computed style of the current tag and of its parent.
pub(crate) struct Styles {
    pub tag_style: Props,
    pub parent_style: Props,
}

impl Writer {
    pub(crate) fn gdoc_styles(&mut self, _tag: &str, attrs: &[Attr<'_>], start: bool) -> Styles {
        if start {
            let parent_style = self
                .tag_stack
                .last()
                .map(|t| t.style.clone())
                .unwrap_or_default();
            let class = super::attr(attrs, "class").flatten();
            let style = super::attr(attrs, "style").flatten();
            let tag_style = element_style(class, style, &self.style_def, &parent_style);
            self.tag_stack.push(StyledTag {
                style: tag_style.clone(),
            });
            Styles {
                tag_style,
                parent_style,
            }
        } else {
            let tag_style = self.tag_stack.pop().map(|t| t.style).unwrap_or_default();
            let parent_style = self
                .tag_stack
                .last()
                .map(|t| t.style.clone())
                .unwrap_or_default();
            Styles {
                tag_style,
                parent_style,
            }
        }
    }

    /// `HTML2Text.handle_emphasis(start, tag_style, parent_style)`.
    pub(crate) fn gdoc_after(&mut self, _tag: &str, start: bool, g: &Styles) {
        let tag_em = google_text_emphasis(&g.tag_style);
        let parent_em = google_text_emphasis(&g.parent_style);
        let strike = tag_em.contains(&"line-through") && self.s.hide_strikethrough;
        // Bold when the element has a bold weight its parent does not have (by value).
        let bold = tag_em
            .iter()
            .any(|v| BOLD_TEXT_STYLE_VALUES.contains(v) && !parent_em.contains(v));
        let italic = tag_em.contains(&"italic") && !parent_em.contains(&"italic");
        let fixed = google_fixed_width_font(&g.tag_style)
            && !google_fixed_width_font(&g.parent_style)
            && !self.pre;
        if start {
            if bold || italic || fixed {
                self.emphasis += 1;
            }
            if strike {
                self.quiet += 1;
            }
            if italic {
                let m = self.s.emphasis_mark.clone();
                self.o(&m, false, Force::No);
                self.drop_white_space += 1;
            }
            if bold {
                let m = self.s.strong_mark.clone();
                self.o(&m, false, Force::No);
                self.drop_white_space += 1;
            }
            if fixed {
                self.o("`", false, Force::No);
                self.drop_white_space += 1;
                self.code = true;
            }
        } else {
            if bold || italic || fixed {
                self.emphasis -= 1;
                self.space = false;
            }
            if fixed {
                if self.drop_white_space != 0 {
                    self.drop_white_space -= 1;
                } else {
                    self.o("`", false, Force::No);
                }
                self.code = false;
            }
            if bold {
                if self.drop_white_space != 0 {
                    self.drop_white_space -= 1;
                } else {
                    let m = self.s.strong_mark.clone();
                    self.o(&m, false, Force::No);
                }
            }
            if italic {
                if self.drop_white_space != 0 {
                    self.drop_white_space -= 1;
                } else {
                    let m = self.s.emphasis_mark.clone();
                    self.o(&m, false, Force::No);
                }
            }
            if (bold || italic) && self.emphasis == 0 {
                self.o(" ", false, Force::No);
            }
            if strike {
                self.quiet -= 1;
            }
        }
    }
}
