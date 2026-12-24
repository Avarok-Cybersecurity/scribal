//! The wrapping pass: re-wraps each line of the raw text to the body width, leaves code,
//! list, table and (optionally) link lines alone, and collapses runs of blank lines.

use crate::error::Result;
use crate::settings::WrapSettings;
use crate::text::chars::{is_decimal, is_space, lstrip};
use crate::text::wrap::wrap;

/// `config.RE_LINK.search(line)`: `(\[.*?\] ?\(.*?\))|(\[.*?\]:.*?)`.
fn has_link(line: &str) -> bool {
    let Some(open) = line.find('[') else {
        return false;
    };
    let rest = &line[open + 1..];
    for (j, _) in rest.match_indices(']') {
        let after = &rest[j + 1..];
        if after.starts_with(':') {
            return true;
        }
        let paren = after.strip_prefix(' ').unwrap_or(after);
        if let Some(inner) = paren.strip_prefix('(') {
            if inner.contains(')') {
                return true;
            }
        }
        if after.starts_with('(') && after[1..].contains(')') {
            return true;
        }
    }
    false
}

/// `\d+\.\s` or `[-\*\+]\s` at the start of `s`.
fn starts_list_item(s: &str) -> bool {
    let mut chars = s.chars();
    match chars.next() {
        Some('-' | '*' | '+') => chars.next().is_some_and(is_space),
        Some(c) if is_decimal(c) => {
            let rest = s.trim_start_matches(is_decimal);
            let mut r = rest.chars();
            r.next() == Some('.') && r.next().is_some_and(is_space)
        }
        _ => false,
    }
}

/// A line left unwrapped whose first character is whitespace and whose second is `+`
/// (`" + x"`, `"\t+x"`) is dropped by the wrapping pass, and the blank-line counter is left
/// as it was (observed behaviour).
fn is_dropped_plus_line(para: &str) -> bool {
    let mut chars = para.chars();
    chars.next().is_some_and(is_space) && chars.next() == Some('+')
}

/// `utils.skipwrap`: true when the wrapping pass must leave `para` alone.
pub fn skipwrap(para: &str, wrap_links: bool, wrap_list_items: bool, wrap_tables: bool) -> bool {
    if !wrap_links && has_link(para) {
        return true;
    }
    if para.starts_with("    ") || para.starts_with('\t') {
        return true;
    }
    let stripped = lstrip(para);
    // `--` then anything but a third dash reads as a dash in prose, and wraps.
    if let Some(rest) = stripped.strip_prefix("--") {
        if rest.chars().next().is_some_and(|c| c != '-') {
            return false;
        }
    }
    if (stripped.starts_with('-') || stripped.starts_with('*')) && !stripped.starts_with("**") {
        return !wrap_list_items;
    }
    if starts_list_item(stripped) {
        return true;
    }
    !wrap_tables && para.contains(" | ")
}

/// `HTML2Text.optwrap(text)`.
pub fn optwrap(text: &str, s: &WrapSettings<'_>) -> Result<String> {
    let width = match s.body_width {
        None | Some(0) => return Ok(text.to_owned()),
        Some(w) => w,
    };
    let mut result = String::with_capacity(text.len() + text.len() / 16);
    let mut newlines = 0u8;
    let mut in_code = false;
    let mut bullet = String::from("  ");
    bullet.push_str(s.ul_item_mark);
    for para in text.split('\n') {
        if s.backquote_code_style && lstrip(para).starts_with("```") {
            in_code = !in_code;
            if in_code {
                result.push_str(para);
                result.push('\n');
                newlines = 1;
                continue;
            }
        } else if in_code {
            result.push_str(para);
            result.push('\n');
            newlines = 1;
            continue;
        }
        if para.is_empty() {
            if newlines < 2 {
                result.push('\n');
                newlines += 1;
            }
            continue;
        }
        if skipwrap(para, s.wrap_links, s.wrap_list_items, s.wrap_tables) {
            if is_dropped_plus_line(para) {
                continue;
            }
            result.push_str(para);
            result.push('\n');
            newlines = 1;
            continue;
        }
        let indent = if para.starts_with(bullet.as_str()) {
            "    "
        } else if para.starts_with("> ") {
            "> "
        } else {
            ""
        };
        let plain = para.is_ascii()
            && !para
                .bytes()
                .any(|b| matches!(b, b'\t' | b'\r' | 0x0b | 0x0c | 0x1c..=0x1f));
        if plain && (para.len() as i64) <= width {
            wrap_short(para, &mut result);
        } else {
            for (n, line) in wrap(para, width, indent)?.iter().enumerate() {
                if n > 0 {
                    result.push('\n');
                }
                result.push_str(line);
            }
        }
        if para.ends_with("  ") {
            result.push_str("  \n");
            newlines = 1;
        } else if !indent.is_empty() {
            result.push('\n');
            newlines = 1;
        } else {
            result.push_str("\n\n");
            newlines = 2;
        }
    }
    Ok(result)
}

/// Fast path for an ASCII line that fits: textwrap only strips its trailing spaces (and the
/// line, when it is all spaces).
fn wrap_short(para: &str, out: &mut String) {
    out.push_str(para.trim_end_matches(' '));
}
