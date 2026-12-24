//! Text events: character data, character references and named entities.

use super::{Force, Writer, NBSP_PLACEHOLDER};
use crate::error::{Error, ErrorKind, Result};
use crate::text::chars::{is_space, strip};
use crate::text::css::dumb_css_parser;
use crate::text::entities::html5;
use crate::text::escape::escape_md_section;
use crate::text::intlimit::IntLimit;
use crate::text::pyint;
use std::collections::HashMap;

/// The names `unifiable` knows, for listing the table.
pub const UNIFIABLE_NAMES: [&str; 38] = [
    "rsquo", "lsquo", "rdquo", "ldquo", "copy", "mdash", "nbsp", "rarr", "larr", "middot", "ndash",
    "oelig", "aelig", "agrave", "aacute", "acirc", "atilde", "auml", "aring", "egrave", "eacute",
    "ecirc", "euml", "igrave", "iacute", "icirc", "iuml", "ograve", "oacute", "ocirc", "otilde",
    "ouml", "ugrave", "uacute", "ucirc", "uuml", "lrm", "rlm",
];

/// `config.UNIFIABLE`: named entities written as ASCII unless `unicode_snob` is set.
pub fn unifiable(name: &str) -> Option<&'static str> {
    Some(match name {
        "rsquo" | "lsquo" => "'",
        "rdquo" | "ldquo" => "\"",
        "copy" => "(C)",
        "mdash" => "--",
        "nbsp" => " ",
        "rarr" => "->",
        "larr" => "<-",
        "middot" => "*",
        "ndash" => "-",
        "oelig" => "oe",
        "aelig" => "ae",
        "agrave" | "aacute" | "acirc" | "atilde" | "auml" | "aring" => "a",
        "egrave" | "eacute" | "ecirc" | "euml" => "e",
        "igrave" | "iacute" | "icirc" | "iuml" => "i",
        "ograve" | "oacute" | "ocirc" | "otilde" | "ouml" => "o",
        "ugrave" | "uacute" | "ucirc" | "uuml" => "u",
        "lrm" | "rlm" => "",
        _ => return None,
    })
}

/// `utils.unifiable_n`: code point → ASCII text.
pub fn unifiable_n(cp: u32) -> Option<&'static str> {
    Some(match cp {
        169 => "(C)",
        183 => "*",
        224..=229 => "a",
        230 => "ae",
        232..=235 => "e",
        236..=239 => "i",
        242..=246 => "o",
        249..=252 => "u",
        339 => "oe",
        8206 | 8207 => "",
        8211 => "-",
        8212 => "--",
        8216 | 8217 => "'",
        8220 | 8221 => "\"",
        8592 => "<-",
        8594 => "->",
        _ => return None,
    })
}

/// `utils.control_character_replacements` (the WHATWG C1 substitutions).
pub fn control_replacement(cp: u32) -> Option<u32> {
    Some(match cp {
        128 => 8364,
        130 => 8218,
        131 => 402,
        132 => 8222,
        133 => 8230,
        134 => 8224,
        135 => 8225,
        136 => 710,
        137 => 8240,
        138 => 352,
        139 => 8249,
        140 => 338,
        142 => 381,
        145 => 8216,
        146 => 8217,
        147 => 8220,
        148 => 8221,
        149 => 8226,
        150 => 8211,
        151 => 8212,
        152 => 732,
        153 => 8482,
        154 => 353,
        155 => 8250,
        156 => 339,
        158 => 382,
        159 => 376,
        _ => return None,
    })
}

/// `HTML2Text.charref(name)`: `int()` of the name (hexadecimal after `x`), then the character.
pub fn charref(name: &str, unicode_snob: bool, limit: IntLimit) -> Result<String> {
    let num = match name.chars().next() {
        None => return Err(Error::new(ErrorKind::Index, "string index out of range")),
        Some('x' | 'X') => pyint::parse(&name[1..], 16, limit)?,
        Some(_) => pyint::parse(name, 10, limit)?,
    };
    let mut cp = if num.negative {
        u32::MAX
    } else {
        u32::try_from(num.magnitude).unwrap_or(u32::MAX)
    };
    if let Some(r) = control_replacement(cp) {
        cp = r;
    }
    if !unicode_snob {
        if let Some(s) = unifiable_n(cp) {
            return Ok(s.to_owned());
        }
    }
    Ok(char::from_u32(cp)
        .filter(|_| cp != 0)
        .unwrap_or('\u{fffd}')
        .to_string())
}

/// `HTML2Text.entityref(name)`. `custom` is a changed `config.UNIFIABLE`, used in place of
/// the stock table when given.
pub fn entityref(
    name: &str,
    unicode_snob: bool,
    custom: Option<&HashMap<String, String>>,
) -> String {
    if !unicode_snob {
        if let Some(table) = custom {
            if let Some(s) = table.get(name) {
                return s.clone();
            }
        } else if name != "nbsp" {
            if let Some(s) = unifiable(name) {
                return s.to_owned();
            }
        }
    }
    if name == "nbsp" {
        return NBSP_PLACEHOLDER.to_owned();
    }
    match html5(&format!("{name};")) {
        Some(v) => v.to_owned(),
        None => format!("&{name};"),
    }
}

impl Writer {
    /// `HTML2Text.handle_data(data, entity_char)`.
    /// Text inside a link that has written nothing yet: when it equals an absolute `href`
    /// (and `use_setting` is false or automatic links are on) it is written as `<href>` and
    /// true is returned; otherwise the link's `[` is written and the caller writes the text.
    pub(crate) fn automatic_link_text(&mut self, data: &str, use_setting: bool) -> bool {
        let Some(href) = self.maybe_automatic_link.take() else {
            return false;
        };
        if href == data && (!use_setting || self.s.use_automatic_links) && is_absolute(&href) {
            self.o(&format!("<{data}>"), false, Force::No);
            self.empty_link = false;
            self.maybe_automatic_link = Some(href);
            return true;
        }
        self.o("[", false, Force::No);
        self.empty_link = false;
        false
    }

    pub(crate) fn handle_data(&mut self, data: &str, entity_char: bool) {
        if data.is_empty() {
            return;
        }
        let mut data = std::borrow::Cow::Borrowed(data);
        if self.stressed {
            data = std::borrow::Cow::Owned(strip(&data).to_owned());
            self.stressed = false;
            self.preceding_stressed = true;
        } else if self.preceding_stressed {
            let first = data.chars().next();
            let spaced = first.is_some_and(|c| !is_space(c) && !"][(){}.!?".contains(c));
            let tag = self.current_tag.as_str();
            if spaced && crate::text::hn(tag) == 0 && !matches!(tag, "a" | "code" | "pre") {
                data = std::borrow::Cow::Owned(format!(" {data}"));
            }
            self.preceding_stressed = false;
        }
        if self.style != 0 && self.s.google_doc {
            for (sel, props) in dumb_css_parser(&data) {
                match self.style_def.iter_mut().find(|(s, _)| *s == sel) {
                    Some(slot) => slot.1 = props,
                    None => self.style_def.push((sel, props)),
                }
            }
        }
        if self.automatic_link_text(&data, true) {
            return;
        }
        if !self.code && !self.pre && !entity_char {
            data = std::borrow::Cow::Owned(escape_md_section(&data, self.s.escape_snob));
        }
        self.preceding_data.clear();
        self.preceding_data.push_str(&data);
        self.o(&data, true, Force::No);
    }
}

/// `^[a-zA-Z+]+://`, the matcher for automatic links.
pub fn is_absolute(href: &str) -> bool {
    let scheme = href
        .bytes()
        .take_while(|c| c.is_ascii_alphabetic() || *c == b'+')
        .count();
    scheme > 0 && href[scheme..].starts_with("://")
}
