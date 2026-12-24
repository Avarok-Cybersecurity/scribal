//! The CSS helpers of `html2text.utils` that google_doc mode uses: a declaration-list parser,
//! a style-sheet parser and the style queries.

use crate::text::chars::{is_space, strip};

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
    let mut props = Props::new();
    for decl in style.split(';') {
        if let Some((k, v)) = decl.split_once(':') {
            set(&mut props, strip(k).to_lowercase(), strip(v).to_lowercase());
        }
    }
    props
}

/// `utils.dumb_css_parser(data)`: selector → properties; `None` stands for the empty result.
pub fn dumb_css_parser(data: &str) -> Vec<(String, Props)> {
    let mut data = format!("{data};");
    while let Some(at) = data.find("@import") {
        let end = data[at..].find(';').map_or(data.len(), |o| at + o + 1);
        data.replace_range(at..end, "");
    }
    let mut rules: Vec<(String, Props)> = Vec::new();
    for piece in data.split('}') {
        if !strip(piece).contains('{') {
            continue;
        }
        let mut parts = piece.split('{');
        let (Some(sel), Some(decls), None) = (parts.next(), parts.next(), parts.next()) else {
            return Vec::new();
        };
        let sel = strip(sel).to_owned();
        let props = dumb_property_dict(decls);
        match rules.iter_mut().find(|(s, _)| *s == sel) {
            Some(slot) => slot.1 = props,
            None => rules.push((sel, props)),
        }
    }
    rules
}

/// `utils.element_style(attrs, style_def, parent_style)`.
pub fn element_style(
    class: Option<&str>,
    style: Option<&str>,
    style_def: &[(String, Props)],
    parent: &Props,
) -> Props {
    let mut out = parent.clone();
    if let Some(class) = class {
        for name in class.split(is_space).filter(|s| !s.is_empty()) {
            let key = format!(".{name}");
            if let Some((_, props)) = style_def.iter().find(|(s, _)| *s == key) {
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
    }
}
