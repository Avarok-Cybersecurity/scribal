//! Shared helpers for the integration tests: the interface defaults (a test fixture; the
//! shipped defaults live in the Python settings table) and golden-case loading.
#![allow(dead_code)]

use scribal_core::{Revision, Settings};
use serde_json::Value;

/// The `html.parser` of CPython 3.13.3, on which the golden cases were recorded.
pub const GOLDEN: Revision = Revision::V3_10_0;

/// html2text 2025.4.15's documented defaults (docs/spec/01-api.md), for tests only.
pub fn defaults() -> Settings {
    Settings {
        body_width: Some(78),
        baseurl: String::new(),
        unicode_snob: false,
        escape_snob: false,
        links_each_paragraph: false,
        inline_links: true,
        protect_links: false,
        wrap_links: true,
        wrap_list_items: false,
        wrap_tables: false,
        google_doc: false,
        ul_item_mark: "*".into(),
        emphasis_mark: "_".into(),
        strong_mark: "**".into(),
        single_line_break: false,
        use_automatic_links: true,
        hide_strikethrough: false,
        mark_code: false,
        backquote_code_style: false,
        pad_tables: false,
        default_image_alt: String::new(),
        open_quote: "\"".into(),
        close_quote: "\"".into(),
        include_sup_sub: false,
        google_list_indent: 36,
        ignore_links: false,
        ignore_mailto_links: false,
        ignore_images: false,
        images_as_html: false,
        images_to_alt: false,
        images_with_size: false,
        ignore_emphasis: false,
        bypass_tables: false,
        ignore_tables: false,
        skip_internal_links: true,
        unifiable: None,
        // CPython 3.13.3's default limit, where the goldens were recorded.
        int_limit: scribal_core::text::intlimit::IntLimit {
            max_digits: 4300,
            wording: scribal_core::text::intlimit::LimitWording::Digits,
        },
    }
}

fn set(s: &mut Settings, key: &str, v: &Value) {
    let b = || {
        v.as_bool()
            .unwrap_or_else(|| panic!("{key} must be a bool"))
    };
    let st = || {
        v.as_str()
            .unwrap_or_else(|| panic!("{key} must be a string"))
            .to_owned()
    };
    match key {
        "body_width" => s.body_width = v.as_i64(),
        "unicode_snob" => s.unicode_snob = b(),
        "escape_snob" => s.escape_snob = b(),
        "links_each_paragraph" => s.links_each_paragraph = b(),
        "inline_links" => s.inline_links = b(),
        "protect_links" => s.protect_links = b(),
        "wrap_links" => s.wrap_links = b(),
        "wrap_list_items" => s.wrap_list_items = b(),
        "wrap_tables" => s.wrap_tables = b(),
        "google_doc" => s.google_doc = b(),
        "ul_item_mark" => s.ul_item_mark = st(),
        "emphasis_mark" => s.emphasis_mark = st(),
        "strong_mark" => s.strong_mark = st(),
        "single_line_break" => s.single_line_break = b(),
        "use_automatic_links" => s.use_automatic_links = b(),
        "hide_strikethrough" => s.hide_strikethrough = b(),
        "mark_code" => s.mark_code = b(),
        "backquote_code_style" => s.backquote_code_style = b(),
        "pad_tables" => s.pad_tables = b(),
        "default_image_alt" => s.default_image_alt = st(),
        "open_quote" => s.open_quote = st(),
        "close_quote" => s.close_quote = st(),
        "include_sup_sub" => s.include_sup_sub = b(),
        "google_list_indent" => s.google_list_indent = v.as_i64().expect("int"),
        "ignore_links" => s.ignore_links = b(),
        "ignore_mailto_links" => s.ignore_mailto_links = b(),
        "ignore_images" => s.ignore_images = b(),
        "images_as_html" => s.images_as_html = b(),
        "images_to_alt" => s.images_to_alt = b(),
        "images_with_size" => s.images_with_size = b(),
        "ignore_emphasis" => s.ignore_emphasis = b(),
        "bypass_tables" => s.bypass_tables = b(),
        "ignore_tables" => s.ignore_tables = b(),
        "skip_internal_links" => s.skip_internal_links = b(),
        other => panic!("unknown option {other}"),
    }
}

/// One recorded case of docs/spec/golden.jsonl.
pub struct Case {
    pub line: usize,
    pub tag: String,
    pub html: String,
    pub settings: Settings,
    pub out: Option<String>,
    pub error: Option<String>,
}

pub fn golden() -> Vec<Case> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/spec/golden.jsonl");
    let text = std::fs::read_to_string(path).expect("golden.jsonl is readable");
    text.lines()
        .enumerate()
        .map(|(i, line)| {
            let v: Value = serde_json::from_str(line).expect("valid JSON line");
            let mut s = defaults();
            s.baseurl = v["baseurl"].as_str().unwrap_or("").to_owned();
            if !v["bodywidth"].is_null() {
                s.body_width = v["bodywidth"].as_i64();
            }
            for (k, val) in v["options"].as_object().expect("options object") {
                set(&mut s, k, val);
            }
            Case {
                line: i + 1,
                tag: v["tag"].as_str().unwrap_or("").to_owned(),
                html: v["html"].as_str().expect("html").to_owned(),
                settings: s,
                out: v["out"].as_str().map(str::to_owned),
                error: v["error"].as_str().map(str::to_owned),
            }
        })
        .collect()
}
