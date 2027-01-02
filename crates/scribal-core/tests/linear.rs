//! Repeated fragments cost time in proportion to their number. Each text here once took minutes,
//! because every line, bracket or rule searched the rest of the text again.

mod common;

use scribal_core::text::{css, escape, optwrap};
use scribal_core::{Converter, Revision};
use std::time::{Duration, Instant};

const COUNT: usize = 200_000;
const LIMIT: Duration = Duration::from_secs(20);

fn within_the_limit(what: &str, run: impl FnOnce()) {
    let begin = Instant::now();
    run();
    let took = begin.elapsed();
    assert!(took < LIMIT, "{what} took {took:?}");
}

#[test]
fn blank_lines() {
    let html = "\n".repeat(COUNT);
    within_the_limit("blank lines", || {
        let mut converter = Converter::new(common::defaults(), common::GOLDEN);
        let text = converter.handle(&html, None).unwrap();
        assert_eq!(text, "\n\n");
    });
    within_the_limit("blank lines before a list mark", || {
        let text = escape::escape_md_section(&format!("{html}- x"), false);
        assert!(text.ends_with("\n\\- x"));
    });
}

#[test]
fn brackets_without_an_end() {
    let text = "[](".repeat(COUNT);
    within_the_limit("brackets", || {
        assert!(optwrap::skipwrap(&text, false, true, true) == text.contains(')'));
    });
}

#[test]
fn style_sheets() {
    let imports = "@import x;".repeat(COUNT);
    within_the_limit("imports", || {
        assert!(css::dumb_css_parser(&imports).is_empty())
    });
    let rules: String = (0..COUNT).map(|n| format!(".c{n}{{a:b}}")).collect();
    within_the_limit("rules", || {
        assert_eq!(css::dumb_css_parser(&rules).len(), COUNT);
    });
    let declarations: String = (0..COUNT).map(|n| format!("p{n}:v;")).collect();
    within_the_limit("declarations", || {
        assert_eq!(css::dumb_property_dict(&declarations).len(), COUNT);
    });
}

#[test]
fn references_in_a_title_that_never_ends() {
    let html = format!("<title>{}", "& </".repeat(COUNT));
    let newest = Revision::ALL[Revision::ALL.len() - 1];
    within_the_limit("references", || {
        let raw = Converter::new(common::defaults(), newest).handle(&html, None);
        assert!(raw.is_ok());
    });
}
