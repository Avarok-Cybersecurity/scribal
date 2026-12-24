//! Regression cases for the first write after an empty `<pre>` inside a list inside a block
//! quote. The quote prefix of that write is chosen as if the write began with the newline that
//! opens the block (a newline the list layout then drops), so it keeps its trailing space.
//! Expected values are black-box observations of html2text 2025.4.15.

mod common;

use scribal_core::Converter;

const CASES: &[(&str, i64, &str)] = &[
    (
        "<blockquote>x<ul><pre></pre><blockquote>",
        0,
        "> x\n> \n> > \n",
    ),
    (
        "<blockquote>x<ul><pre></pre><blockquote>",
        78,
        "> x\n>\n> >\n\n",
    ),
    (
        "<blockquote>x<ul><pre></pre><blockquote>y",
        0,
        "> x\n> \n> > y\n",
    ),
    (
        "<blockquote>x<ul><pre></pre><blockquote>y",
        78,
        "> x\n>\n> > y\n\n",
    ),
    (
        "<blockquote>x<ol><pre></pre><blockquote>",
        0,
        "> x\n> \n> > \n",
    ),
    (
        "<blockquote>x<ol><pre></pre><blockquote>",
        78,
        "> x\n>\n> >\n\n",
    ),
    (
        "<blockquote>x<ul><ul><pre></pre><blockquote>",
        0,
        "> x\n> \n> > \n",
    ),
    (
        "<blockquote>x<ul><ul><pre></pre><blockquote>",
        78,
        "> x\n>\n> >\n\n",
    ),
    (
        "<blockquote><blockquote>x<ul><pre></pre><blockquote>",
        0,
        "> > x\n>> \n>> > \n",
    ),
    (
        "<blockquote><blockquote>x<ul><pre></pre><blockquote>",
        78,
        "> > x\n>>\n\n>> >\n\n",
    ),
    (
        "<blockquote>x<ul><pre></pre><pre></pre><blockquote>",
        0,
        "> x\n> \n> > \n",
    ),
    (
        "<blockquote>x<ul><pre></pre><pre></pre><blockquote>",
        78,
        "> x\n>\n> >\n\n",
    ),
    (
        "<blockquote>x<ul><pre>a</pre><blockquote>",
        0,
        "> x\n>     \n>     a\n>\n>> \n",
    ),
    (
        "<blockquote>x<ul><pre>a</pre><blockquote>",
        78,
        "> x\n>  \n>     a\n>\n\n>>\n\n",
    ),
    (
        "<blockquote>x<pre></pre><blockquote>",
        0,
        "> x\n> \n> \n> \n",
    ),
    (
        "<blockquote>x<pre></pre><blockquote>",
        78,
        "> x\n>\n>\n>\n\n",
    ),
    (
        "<blockquote>x<ul><li><pre></pre><blockquote>",
        0,
        "> x\n> \n>   * > \n",
    ),
    (
        "<blockquote>x<ul><li><pre></pre><blockquote>",
        78,
        "> x\n>\n>   * >\n\n",
    ),
    ("<blockquote>x<ul><pre></pre>y", 0, "> x\n> \n> y\n"),
    ("<blockquote>x<ul><pre></pre>y", 78, "> x\n>\n> y\n\n"),
];

#[test]
fn first_write_after_an_empty_pre_in_a_quoted_list() {
    let mut failures = Vec::new();
    for &(html, width, expected) in CASES {
        let mut s = common::defaults();
        s.body_width = Some(width);
        let got = Converter::new(s, common::GOLDEN)
            .handle(html, None)
            .expect("conversion");
        if got != expected {
            failures.push(format!(
                "{html:?} width {width}: got {got:?}, want {expected:?}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
