//! Inline marks: emphasis, strong, strike-through and inline code.

use super::{Force, Writer};

/// An em mark after text ending in any character outside Python's `string.whitespace` and
/// `string.punctuation` gets a separating space.
fn needs_space_before_em(c: char) -> bool {
    !(c.is_ascii_whitespace() || c == '\x0b' || c.is_ascii_punctuation())
}

impl Writer {
    /// `em`/`i`/`u`, `strong`/`b` and `del`/`strike`/`s`.
    pub(crate) fn emphasis_tag(&mut self, tag: &str, start: bool) {
        let (mark, is_em) = match tag {
            "em" | "i" | "u" => (self.s.emphasis_mark.clone(), true),
            "strong" | "b" => (self.s.strong_mark.clone(), false),
            _ => ("~~".to_owned(), false),
        };
        let is_del = matches!(tag, "del" | "strike" | "s");
        if self.s.ignore_emphasis && !is_del {
            return;
        }
        if start {
            let last = self.preceding_data.chars().next_back();
            let space = if is_em {
                last.is_some_and(needs_space_before_em)
            } else {
                last.is_some() && last == mark.chars().next()
            };
            let text = if space {
                self.preceding_data.push(' ');
                format!(" {mark}")
            } else {
                mark.clone()
            };
            self.o(&text, false, Force::No);
            self.stressed = true;
        } else {
            self.o(&mark, false, Force::No);
        }
    }

    /// `code`/`tt`/`kbd`: backticks outside `<pre>`.
    /// `code`, `tt`, `kbd`: a backtick that toggles code mode (so a stray end tag opens it).
    pub(crate) fn code_tag(&mut self) {
        if self.pre {
            return;
        }
        self.o("`", false, Force::No);
        self.code = !self.code;
    }
}
