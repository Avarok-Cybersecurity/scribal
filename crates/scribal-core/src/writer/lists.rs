//! Lists: `ul`, `ol` and `li`, including google_doc nesting from `margin-left`.

use super::gdoc::Styles;
use super::{attr, Force, ListEl, Writer};
use crate::error::{Error, ErrorKind, Result};
use crate::text::css::{get, google_list_style};
use crate::tokenizer::Attr;

/// Python's `int(text)` for decimal text: surrounding whitespace, a sign and `_` separators.
pub fn py_int(text: &str) -> Option<i64> {
    let t = crate::text::chars::strip(text);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'-') => (true, &t[1..]),
        Some(b'+') => (false, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let mut v: i64 = 0;
    for c in digits.chars().filter(|&c| c != '_') {
        let d = c
            .to_digit(10)
            .or_else(|| crate::text::chars::decimal_value(c))? as i64;
        v = v.checked_mul(10)?.checked_add(d)?;
    }
    Some(if neg { -v } else { v })
}

/// `utils.list_numbering_start(attrs)`.
pub fn list_numbering_start(attrs: &[Attr<'_>]) -> i64 {
    numbering_start(attr(attrs, "start").flatten())
}

/// `utils.list_numbering_start` on the value of `start`: `int(start) - 1`, else 0.
pub fn numbering_start(start: Option<&str>) -> i64 {
    start.and_then(py_int).map_or(0, |n| n - 1)
}

/// `HTML2Text.google_nest_count(style)`: list depth from `margin-left` in `indent` steps.
pub fn nest_count(style: &crate::text::css::Props, indent: i64) -> Result<i64> {
    let Some(margin) = get(style, "margin-left") else {
        return Ok(0);
    };
    let head: String = {
        let n = margin.chars().count().saturating_sub(2);
        margin.chars().take(n).collect()
    };
    let value = py_int(&head).ok_or_else(|| {
        Error::new(
            ErrorKind::Value,
            format!(
                "invalid literal for int() with base 10: {}",
                crate::error::py_repr(&head)
            ),
        )
    })?;
    if indent == 0 {
        return Err(Error::new(
            ErrorKind::ZeroDivision,
            "integer division or modulo by zero",
        ));
    }
    let q = value / indent;
    Ok(if value % indent != 0 && ((value < 0) != (indent < 0)) {
        q - 1
    } else {
        q
    })
}

impl Writer {
    pub(crate) fn google_nest_count(&self, style: &crate::text::css::Props) -> Result<i64> {
        nest_count(style, self.s.google_list_indent)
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
            let num = list_numbering_start(attrs);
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
            "  ".repeat(self.google_nest_count(&g.tag_style)?.max(0) as usize)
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
                l.num += 1;
                format!("{}. ", l.num)
            }
            _ => format!("{} ", self.s.ul_item_mark),
        };
        self.o(&marker, false, Force::No);
        self.start = true;
        Ok(())
    }
}
