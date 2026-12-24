//! Tables in the three modes: loose pipe tables (optionally marked for padding), raw HTML
//! (`bypass_tables`) and plain rows (`ignore_tables`).

use super::{Force, Writer};
use crate::error::Result;
use crate::text::pad::TABLE_MARKER_FOR_PAD;

impl Writer {
    pub(crate) fn table_tag(&mut self, tag: &str, start: bool) -> Result<()> {
        if self.s.ignore_tables {
            if tag == "tr" && !start {
                self.soft_br();
            }
            return Ok(());
        }
        if self.s.bypass_tables {
            self.bypass_table_tag(tag, start);
            return Ok(());
        }
        match (tag, start) {
            ("table", true) => {
                if self.s.pad_tables {
                    self.o(&format!("<{TABLE_MARKER_FOR_PAD}>"), false, Force::No);
                    self.o("  \n", false, Force::No);
                }
                self.table_start = true;
            }
            ("table", false) => {
                if self.s.pad_tables {
                    self.soft_br();
                    self.o(&format!("</{TABLE_MARKER_FOR_PAD}>"), false, Force::No);
                    self.o("  \n", false, Force::No);
                }
            }
            ("tr", true) => self.td_count = 0,
            ("tr", false) => {
                self.split_next_td = false;
                self.soft_br();
                if self.table_start {
                    let sep = vec!["---"; self.td_count].join("|");
                    self.o(&sep, false, Force::No);
                    self.soft_br();
                    self.table_start = false;
                }
            }
            (_, true) => {
                if self.split_next_td {
                    self.o("| ", false, Force::No);
                }
                self.td_count += 1;
                self.split_next_td = true;
            }
            _ => {}
        }
        Ok(())
    }

    fn bypass_table_tag(&mut self, tag: &str, start: bool) {
        match (tag, start) {
            ("table", true) => {
                self.soft_br();
                self.o("<table>", false, Force::No);
            }
            (_, true) => {
                self.soft_br();
                let open = if tag == "tr" {
                    "<tr>".to_owned()
                } else {
                    format!("<{tag}>\n\n")
                };
                self.o(&open, false, Force::No);
            }
            ("td" | "th", false) => self.o(&format!("\n</{tag}>"), false, Force::No),
            (_, false) => self.o(&format!("</{tag}>"), false, Force::No),
        }
    }
}
