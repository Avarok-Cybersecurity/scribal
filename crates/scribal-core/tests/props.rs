//! Property and fuzz-style tests: no input or setting combination makes the converter panic,
//! and the stages agree with one another.

mod common;

use proptest::prelude::*;
use scribal_core::text::optwrap::optwrap;
use scribal_core::text::urljoin::urljoin;
use scribal_core::{Converter, Settings};

const TAGS: &[&str] = &[
    "p",
    "div",
    "span",
    "b",
    "i",
    "em",
    "strong",
    "u",
    "del",
    "code",
    "kbd",
    "pre",
    "blockquote",
    "q",
    "sup",
    "sub",
    "abbr",
    "a",
    "img",
    "br",
    "hr",
    "h1",
    "h3",
    "ul",
    "ol",
    "li",
    "dl",
    "dt",
    "dd",
    "table",
    "tr",
    "td",
    "th",
    "style",
    "script",
    "head",
    "body",
    "x",
];
const ATTRS: &[&str] = &[
    "",
    " href=\"http://e.com/x\"",
    " href=#f",
    " src=i.png",
    " alt=\"a[b]\"",
    " title=T",
    " width=3",
    " height",
    " start=-2",
    " class=c",
    " style=\"font-weight:bold\"",
    " style=\"margin-left:72pt\"",
    " style=\"font-family:courier new\"",
];
const TEXT: &[&str] = &[
    "a",
    " ",
    "\n",
    "\t",
    "x_y",
    "1. x",
    "+ y",
    "--",
    "&amp;",
    "&nbsp;",
    "&#65",
    "&bogus;",
    "&",
    "<",
    ">",
    "<!-- c -->",
    "<![CDATA[x]]>",
    "<!DOCTYPE x>",
    "\u{a0}",
    "é",
    "中",
    "http://e.com/x",
    "</' + 'script>",
    "<?pi?>",
    "<",
    "&#x110000;",
    "&#0;",
];

fn token() -> impl Strategy<Value = String> {
    prop_oneof![
        (0..TAGS.len(), 0..ATTRS.len(), any::<bool>()).prop_map(|(t, a, end)| if end {
            format!("</{}>", TAGS[t])
        } else {
            format!("<{}{}>", TAGS[t], ATTRS[a])
        }),
        (0..TEXT.len()).prop_map(|i| TEXT[i].to_owned()),
        "[ -~\u{a0}-\u{3000}]{0,8}",
    ]
}

fn document() -> impl Strategy<Value = String> {
    prop::collection::vec(token(), 0..40).prop_map(|v| v.concat())
}

fn settings() -> impl Strategy<Value = Settings> {
    (
        prop::collection::vec(any::<bool>(), 24),
        prop_oneof![Just(None), (-3i64..120).prop_map(Some)],
        prop_oneof![Just(String::new()), Just("http://b/x?q#f".to_owned())],
        -10i64..80,
    )
        .prop_map(|(b, width, baseurl, indent)| {
            let mut s = common::defaults();
            s.body_width = width;
            s.baseurl = baseurl;
            s.google_list_indent = indent;
            let flags: [&mut bool; 24] = [
                &mut s.unicode_snob,
                &mut s.escape_snob,
                &mut s.links_each_paragraph,
                &mut s.inline_links,
                &mut s.protect_links,
                &mut s.wrap_links,
                &mut s.wrap_list_items,
                &mut s.wrap_tables,
                &mut s.google_doc,
                &mut s.single_line_break,
                &mut s.use_automatic_links,
                &mut s.hide_strikethrough,
                &mut s.mark_code,
                &mut s.backquote_code_style,
                &mut s.pad_tables,
                &mut s.include_sup_sub,
                &mut s.ignore_links,
                &mut s.ignore_mailto_links,
                &mut s.ignore_images,
                &mut s.images_as_html,
                &mut s.images_to_alt,
                &mut s.images_with_size,
                &mut s.bypass_tables,
                &mut s.ignore_tables,
            ];
            for (flag, value) in flags.into_iter().zip(b) {
                *flag = value;
            }
            s
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, ..ProptestConfig::default() })]

    /// Any document under any settings converts or fails with an error; it never panics.
    #[test]
    fn never_panics(html in document(), s in settings()) {
        let _ = Converter::new(s, common::GOLDEN).handle(&html, None);
    }

    /// Arbitrary text, including unbalanced markup fragments, never panics either.
    #[test]
    fn arbitrary_text_never_panics(html in "\\PC{0,200}") {
        let _ = Converter::new(common::defaults(), common::GOLDEN).handle(&html, None);
    }

    /// `handle` is the wrapping pass applied to the raw text from feed, feed(""), finish.
    #[test]
    fn handle_is_optwrap_of_the_raw_text(html in document(), s in settings()) {
        let mut s = s;
        s.pad_tables = false;
        let wrap_settings = s.clone();
        let handled = Converter::new(s.clone(), common::GOLDEN).handle(&html, None);
        let mut c = Converter::new(s, common::GOLDEN);
        let staged = c
            .feed(&html, None)
            .and_then(|()| c.feed("", None))
            .and_then(|()| c.finish(None))
            .and_then(|raw| optwrap(&raw, &wrap_settings.wrap()));
        match (handled, staged) {
            (Ok(h), Ok(r)) => prop_assert_eq!(h, r),
            (Err(a), Err(b)) => prop_assert_eq!(a.kind, b.kind),
            (h, r) => prop_assert!(false, "handle {:?} but stages {:?}", h, r),
        }
    }

    /// Joining to an empty base gives the reference back unchanged.
    #[test]
    fn urljoin_with_empty_base_is_identity(url in "\\PC{0,40}") {
        prop_assert_eq!(urljoin("", &url).unwrap(), url);
    }
}
