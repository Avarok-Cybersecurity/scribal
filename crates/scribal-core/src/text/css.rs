//! The CSS helpers of `html2text.utils` that google_doc mode uses: a declaration-list parser,
//! a style-sheet parser and the style queries.

use crate::text::chars::{is_space, strip};
use std::collections::HashMap;

/// An insertion-ordered property map, as a Python dict behaves.
pub type Props = Vec<(String, String)>;

pub fn get<'a>(props: &'a Props, key: &str) -> Option<&'a str> {
    props
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

pub fn set(props: &mut Props, key: String, value: String) {
    match props.iter_mut().find(|(k, _)| *k == key) {
        Some(slot) => slot.1 = value,
        None => props.push((key, value)),
    }
}

pub fn update(props: &mut Props, other: &Props) {
    for (k, v) in other {
        set(props, k.clone(), v.clone());
    }
}

/// `utils.dumb_property_dict(style)`.
pub fn dumb_property_dict(style: &str) -> Props {
    let pairs = style.split(';').filter_map(|decl| decl.split_once(':'));
    in_order(pairs.map(|(k, v)| (strip(k).to_lowercase(), strip(v).to_lowercase())))
}

/// The pairs as a Python dict keeps them: a key's place is its first, its value the last.
fn in_order<V>(pairs: impl Iterator<Item = (String, V)>) -> Vec<(String, V)> {
    let mut places: HashMap<String, usize> = HashMap::new();
    let mut out: Vec<(String, V)> = Vec::new();
    for (key, value) in pairs {
        match places.get(&key) {
            Some(&at) => out[at].1 = value,
            None => {
                places.insert(key.clone(), out.len());
                out.push((key, value));
            }
        }
    }
    out
}

const IMPORT: &str = "@import";

/// `css` without its `@import` rules, the first one removed until there is none: what is left of
/// one and right of it may form the next.
fn without_imports(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    loop {
        let joined = (1..IMPORT.len())
            .rev()
            .find(|&k| out.ends_with(&IMPORT[..k]) && rest.starts_with(&IMPORT[k..]));
        if let Some(k) = joined {
            out.truncate(out.len() - k);
        } else if let Some(at) = rest.find(IMPORT) {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
        } else {
            out.push_str(rest);
            return out;
        }
        rest = rest.split_once(';').map_or("", |(_, after)| after);
    }
}

/// `utils.dumb_css_parser(data)`: selector → properties; `None` stands for the empty result.
pub fn dumb_css_parser(data: &str) -> Vec<(String, Props)> {
    let data = without_imports(&format!("{data};"));
    let mut rules: Vec<(String, Props)> = Vec::new();
    for piece in data.split('}') {
        if !strip(piece).contains('{') {
            continue;
        }
        let mut parts = piece.split('{');
        let (Some(sel), Some(decls), None) = (parts.next(), parts.next(), parts.next()) else {
            return Vec::new();
        };
        rules.push((strip(sel).to_owned(), dumb_property_dict(decls)));
    }
    in_order(rules.into_iter())
}

/// `utils.element_style(attrs, style_def, parent_style)`.
pub fn element_style(
    class: Option<&str>,
    style: Option<&str>,
    style_def: &HashMap<String, Props>,
    parent: &Props,
) -> Props {
    let mut out = parent.clone();
    if let Some(class) = class {
        for name in class.split(is_space).filter(|s| !s.is_empty()) {
            if let Some(props) = style_def.get(&format!(".{name}")) {
                update(&mut out, props);
            }
        }
    }
    if let Some(style) = style {
        update(&mut out, &dumb_property_dict(style));
    }
    out
}

/// `utils.google_list_style(style)`: "ul" or "ol".
pub fn google_list_style(style: &Props) -> &'static str {
    match get(style, "list-style-type") {
        Some("disc" | "circle" | "square" | "none") => "ul",
        _ => "ol",
    }
}

/// `utils.google_text_emphasis(style)`.
pub fn google_text_emphasis(style: &Props) -> Vec<&str> {
    ["text-decoration", "font-style", "font-weight"]
        .iter()
        .filter_map(|k| get(style, k))
        .collect()
}

/// `utils.google_fixed_width_font(style)`.
pub fn google_fixed_width_font(style: &Props) -> bool {
    matches!(get(style, "font-family"), Some("courier new" | "consolas"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_the_spec() {
        let p = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        assert_eq!(
            dumb_property_dict("a : b ; c:d"),
            vec![p("a", "b"), p("c", "d")]
        );
        assert_eq!(dumb_property_dict("a:b:c"), vec![p("a", "b:c")]);
        assert_eq!(
            dumb_css_parser(".x{a:b}.x{c:d}"),
            vec![(".x".to_owned(), vec![p("c", "d")])]
        );
        assert_eq!(dumb_css_parser("@media p{.y{c:d}}"), vec![]);
        assert_eq!(
            dumb_css_parser("{a:b}"),
            vec![(String::new(), vec![p("a", "b")])]
        );
        assert_eq!(dumb_css_parser("@import url(x);.a{b:c}").len(), 1);
        assert_eq!(without_imports("a@im@import x;port y;b@import"), "ab");
        assert_eq!(without_imports("@i@im@import;port;c"), "@ic");
    }
}
