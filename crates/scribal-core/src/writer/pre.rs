//! Preformatted blocks, with the `mark_code` and `backquote_code_style` variants.

use super::Writer;

impl Writer {
    /// The indent of a preformatted line, computed at each write from the current list.
    pub(crate) fn pre_line_indent(&self) -> String {
        let mut indent = if self.lists.is_empty() {
            String::new()
        } else {
            self.list_code_indent.clone()
        };
        if !self.s.backquote_code_style {
            indent.push_str("    ");
        }
        indent
    }

    pub(crate) fn pre_tag(&mut self, start: bool) {
        if start {
            self.startpre = true;
            self.pre = true;
            self.pre_prefix.clear();
            self.p();
        } else {
            if self.s.backquote_code_style {
                let fence = format!("\n{}```", self.pre_prefix);
                self.out(&fence);
            }
            self.pre = false;
            if self.s.mark_code {
                self.out("\n[/code]");
            }
            self.p();
        }
    }
}
