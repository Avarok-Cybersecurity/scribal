//! Lists: `ul`, `ol` and `li`, including google_doc nesting from `margin-left`.

use super::gdoc::Styles;
use super::{attr, Force, ListEl, Writer};
use crate::error::{Error, ErrorKind, Result};
use crate::text::bigdec::BigDec;
use crate::text::css::{get, google_list_style};
use crate::text::intlimit::IntLimit;
use crate::text::pyint;
use crate::tokenizer::Attr;

/// `utils.list_numbering_start(attrs)`.
pub fn list_numbering_start(attrs: &[Attr<'_>], limit: IntLimit) -> BigDec {
    numbering_start(attr(attrs, "start").flatten(), limit)
}

/// `utils.list_numbering_start` on the value of `start`: `int(start) - 1`, else 0 (a `ValueError`
/// from `int()`, the digit limit's included, means 0).
pub fn numbering_start(start: Option<&str>, limit: IntLimit) -> BigDec {
    match start.map(|s| pyint::decimal(s, limit)) {
        Some(Ok(mut n)) => {
            n.pred();
            n
        }
        _ => BigDec::zero(),
    }
}

/// `HTML2Text.google_nest_count(style)`: list depth from `margin-left` in `indent` steps.
pub fn nest_count(style: &crate::text::css::Props, indent: i64, limit: IntLimit) -> Result<BigDec> {
    let Some(margin) = get(style, "margin-left") else {
        return Ok(BigDec::zero());
    };
    let head: String = {
        let n = margin.chars().count().saturating_sub(2);
        margin.chars().take(n).collect()
    };
    let value = pyint::decimal(&head, limit)?;
    if indent == 0 {
        return Err(Error::new(
            ErrorKind::ZeroDivision,
            "integer division or modulo by zero",
        ));
    }
    Ok(value.floor_div(indent))
}

/// `"  " * count`, with the `OverflowError`s Python raises for a count no string can hold, and
/// its `MemoryError` for one the allocator refuses (where Rust would abort).
fn indent_of(count: &BigDec) -> Result<String> {
    let overflow = |m: &str| Error::new(ErrorKind::Overflow, m);
    let n = count
        .to_i64()
        .ok_or_else(|| overflow("cannot fit 'int' into an index-sized integer"))?;
    if n > i64::MAX / 2 {
        return Err(overflow("repeated string is too long"));
    }
    let n = usize::try_from(n).unwrap_or(0);
    let mut s = String::new();
    s.try_reserve_exact(2 * n)
        .map_err(|_| Error::new(ErrorKind::Memory, ""))?;
    s.extend(std::iter::repeat_n("  ", n));
    Ok(s)
}

impl Writer {
    pub(crate) fn google_nest_count(&self, style: &crate::text::css::Props) -> Result<BigDec> {
        nest_count(style, self.s.google_list_indent, self.s.int_limit)
    }

    pub(crate) fn list_tag(
        &mut self,
        tag: &str,
        attrs: &[Attr<'_>],
        start: bool,
        gdoc: Option<&Styles>,
    ) -> Result<()> {
        if start {
            let name = match gdoc {
                Some(g) => google_list_style(&g.tag_style),
                None if tag == "ul" => "ul",
                None => "ol",
            };
            if self.lists.is_empty() && !self.last_was_list {
                self.p();
            }
            let num = list_numbering_start(attrs, self.s.int_limit);
            self.lists.push(ListEl { name, num });
        } else {
            if self.lists.pop().is_none() {
                if !self.last_was_list {
                    self.p();
                }
            } else if gdoc.is_none() && self.lists.is_empty() {
                self.o("\n", false, Force::No);
            }
            self.last_was_list = true;
        }
        Ok(())
    }

    pub(crate) fn item_tag(
        &mut self,
        _attrs: &[Attr<'_>],
        start: bool,
        gdoc: Option<&Styles>,
    ) -> Result<()> {
        self.pbr();
        if !start {
            self.list_code_indent.clear();
            return Ok(());
        }
        // `list_indent`: the nesting indent of the plain (non-google_doc) layout.
        let mut list_indent = String::new();
        let written = if let Some(g) = gdoc {
            indent_of(&self.google_nest_count(&g.tag_style)?)?
        } else {
            if !self.lists.is_empty() {
                list_indent.push_str("  ");
                for l in &self.lists[..self.lists.len() - 1] {
                    list_indent.push_str(if l.name == "ul" { "  " } else { "   " });
                }
            }
            list_indent.clone()
        };
        self.list_code_indent.clone_from(&list_indent);
        self.o(&written, false, Force::No);
        // Code under the item lines up after a marker of fixed width (3 for ol, 2 for ul).
        let is_ol = self.lists.last().is_some_and(|l| l.name == "ol");
        list_indent.push_str(if is_ol { "   " } else { "  " });
        self.list_code_indent = list_indent;
        let marker = match self.lists.last_mut() {
            Some(l) if l.name == "ol" => {
                l.num.succ();
                format!("{}. ", l.num.to_str(self.s.int_limit)?)
            }
            _ => format!("{} ", self.s.ul_item_mark),
        };
        self.o(&marker, false, Force::No);
        self.start = true;
        Ok(())
    }
}
