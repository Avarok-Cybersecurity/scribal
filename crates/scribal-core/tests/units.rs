//! Unit tests of the text helpers and the converter, one behaviour per test. Expected values
//! are black-box observations of html2text 2025.4.15 (docs/spec/ and the differential runs).

mod common;

use scribal_core::text::escape::{escape_md, escape_md_section};
use scribal_core::text::optwrap::{optwrap, skipwrap};
use scribal_core::text::pad::{pad_tables_in_text, reformat_table};
use scribal_core::text::urljoin::urljoin;
use scribal_core::text::wrap::wrap;
use scribal_core::{Converter, ErrorKind, Settings};

fn convert(html: &str, tweak: impl FnOnce(&mut Settings)) -> String {
    let mut s = common::defaults();
    tweak(&mut s);
    Converter::new(s, common::GOLDEN)
        .handle(html, None)
        .expect("conversion")
}

fn optwrap_at(text: &str, width: i64) -> String {
    let mut s = common::defaults();
    s.body_width = Some(width);
    optwrap(text, &s.wrap()).expect("optwrap")
}

#[test]
fn escape_md_escapes_brackets_parens_and_backslash() {
    assert_eq!(escape_md("a\\b[c](d)*_"), "a\\\\b\\[c\\]\\(d\\)*_");
}

#[test]
fn escape_md_section_escapes_a_leading_ordered_marker() {
    assert_eq!(escape_md_section("1. x", false), "1\\. x");
    assert_eq!(escape_md_section("a 1. x", false), "a 1. x");
}

#[test]
fn skipwrap_leaves_code_and_list_lines_alone() {
    assert!(skipwrap("    code", true, false, false));
    assert!(skipwrap("1. item", true, true, false));
    assert!(skipwrap("+ item", true, true, false));
    assert!(skipwrap("* item", true, false, false));
    assert!(!skipwrap("* item", true, true, false));
    assert!(!skipwrap("--x prose", true, false, false));
    assert!(skipwrap("a | b", true, false, false));
    assert!(!skipwrap("a | b", true, false, true));
}

#[test]
fn optwrap_wraps_prose_and_collapses_blank_runs() {
    assert_eq!(optwrap_at("aaaa bbbb cccc", 10), "aaaa bbbb\ncccc\n\n");
    assert_eq!(optwrap_at("a\n\n\n\nb", 10), "a\n\nb\n\n");
}

#[test]
fn optwrap_drops_a_skipped_line_with_plus_after_one_space() {
    assert_eq!(optwrap_at(" + x", 10), "");
    assert_eq!(optwrap_at("\t+x", 10), "");
    assert_eq!(optwrap_at("  + x", 10), "  + x\n");
    assert_eq!(optwrap_at(" +x", 10), " +x\n\n");
    assert_eq!(optwrap_at("a\n + x\n\n\nb", 10), "a\n\nb\n\n");
}

#[test]
fn optwrap_is_identity_without_a_width() {
    let mut s = common::defaults();
    s.body_width = Some(0);
    assert_eq!(optwrap("a  b\n\n\n", &s.wrap()).unwrap(), "a  b\n\n\n");
}

#[test]
fn wrap_keeps_long_words_and_breaks_after_hyphens() {
    assert_eq!(
        wrap("a xxxxxxxxxxxxxxx b", 5, "").unwrap(),
        ["a", "xxxxxxxxxxxxxxx", "b"]
    );
    assert_eq!(
        wrap("xxxxxxxxxxxxxxxxxxxx-yyyyy w0", 15, "").unwrap(),
        ["xxxxxxxxxxxxxxxxxxxx-", "yyyyy w0"]
    );
}

#[test]
fn reformat_table_pads_columns() {
    let got = reformat_table(&["a| bb", "---|---", "ccc| d"], 1).unwrap();
    assert_eq!(got, ["| a   | bb |", "|-----|----|", "| ccc | d  |"]);
    assert_eq!(reformat_table(&[], 1).unwrap_err().kind, ErrorKind::Index);
}

#[test]
fn pad_tables_drops_an_unclosed_table() {
    let marker = "special_marker_for_table_padding";
    let text = format!("x\n<{marker}>\na| b\n");
    assert_eq!(pad_tables_in_text(&text, 1).unwrap(), "x");
}

#[test]
fn urljoin_follows_rfc3986_examples() {
    assert_eq!(
        urljoin("http://a/b/c/d;p?q", "../../g").unwrap(),
        "http://a/g"
    );
    assert_eq!(urljoin("http://a/b/", "<x>").unwrap(), "http://a/b/<x>");
    assert_eq!(
        urljoin("http://a/", "http://[::1/").unwrap_err().kind,
        ErrorKind::Value
    );
}

#[test]
fn handle_feeds_an_empty_string_before_closing() {
    assert_eq!(
        convert("&#65aa&#65a&eacute;", |s| s.body_width = Some(10)),
        "&#65aa&#65ae\n\n"
    );
}

#[test]
fn links_escape_url_and_title() {
    let html = "<a href=\"a(b)[c]\" title=\"t(x)\">x</a>";
    assert_eq!(
        convert(html, |_| {}),
        "[x](a\\(b\\)\\[c\\] \"t\\(x\\)\")\n\n"
    );
}

#[test]
fn a_whitespace_title_is_omitted() {
    assert_eq!(
        convert("<a href=u title=\" \t\">x</a>", |_| {}),
        "[x](u)\n\n"
    );
}

#[test]
fn references_are_shared_by_raw_attribute() {
    let html = "<a href=./u>1</a><a href=u>2</a>";
    let got = convert(html, |s| {
        s.inline_links = false;
        s.baseurl = "http://b/".into();
    });
    assert_eq!(
        got,
        "[1][1][2][2]\n\n   [1]: http://b/u\n\n   [2]: http://b/u\n\n"
    );
}

#[test]
fn protect_links_brackets_the_href_before_joining() {
    let got = convert("<a href=\"http://e.com/x\">x</a>", |s| {
        s.protect_links = true;
        s.baseurl = "http://b/x?q#f".into();
    });
    assert_eq!(got, "[x](http://b/<http:/e.com/x>)\n\n");
}

#[test]
fn valueless_width_selects_the_html_image_form() {
    let got = convert("<img src=i.png width height>", |s| {
        s.images_with_size = true
    });
    assert_eq!(got, "<img src='i.png' />\n\n");
}

#[test]
fn alt_equal_to_the_href_makes_an_automatic_link() {
    let html = "<a href=\"http://e/\"><img src=i.png alt=\"http://e/\"></a>";
    let got = convert(html, |s| {
        s.images_to_alt = true;
        s.use_automatic_links = false;
    });
    assert_eq!(got, "<http://e/>\n\n");
}

#[test]
fn a_heading_end_keeps_the_list_flag() {
    assert_eq!(convert("</ul></h3>x<ol></em>", |_| {}), "x_\n\n");
}

#[test]
fn q_tags_toggle_quotes() {
    let got = convert("</q>", |s| s.close_quote = "»".into());
    assert_eq!(got, "\"\n\n");
}

#[test]
fn backquote_fences_use_the_prefix_of_the_last_pre_write() {
    let got = convert("<pre><blockquote>x</pre>", |s| {
        s.backquote_code_style = true
    });
    assert_eq!(got, "\n```\n> x\n> ```\n\n");
}

#[test]
fn code_under_an_item_lines_up_after_a_fixed_width_marker() {
    let got = convert("<ol start=10><li>a<pre>x", |s| s.body_width = Some(0));
    assert_eq!(got, "  10. a\n         \n         x\n");
}

#[test]
fn gdoc_bold_compares_weights_by_value() {
    let html = "<span style='font-weight:bold'>a<span style='font-weight:700'>b";
    assert_eq!(convert(html, |s| s.google_doc = true), "**a**b\n\n");
}
