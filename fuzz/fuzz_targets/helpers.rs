//! The functions behind `scribal.utils`, which a program calls with text of its own: wrapping loses
//! no character and keeps the width, padding keeps every cell, escaping only adds backslashes, and
//! list numbers of any length are the integers that `i128` computes.
#![no_main]
use libfuzzer_sys::fuzz_target;
use scribal_core::text::{
    bigdec::BigDec, css, entities, escape, intlimit::IntLimit, pad, urljoin, wrap,
};
use scribal_core::writer;

/// What wrapping may not change: everything but white space.
fn ink(text: &str) -> String {
    text.chars()
        .filter(|&c| !c.is_whitespace() && !('\u{1c}'..='\u{1f}').contains(&c))
        .collect()
}

fn wrapping(text: &str, width: i64) {
    let lines = wrap::wrap(text, width, "    ").expect("a positive width is accepted");
    assert_eq!(ink(&lines.concat()), ink(text), "characters kept");
    for line in &lines {
        let one_word = !line.trim_start_matches(' ').contains(' ');
        assert!(
            line.chars().count() as i64 <= width || one_word,
            "{line:?} is wider than {width}"
        );
    }
    assert!(
        wrap::wrap(text, 0, "").is_err(),
        "a width of zero is refused"
    );
}

fn padding(text: &str, margin: usize) {
    let rows: Vec<&str> = text.split('\n').collect();
    let padded = pad::reformat_table(&rows, margin).expect("there is a row");
    assert_eq!(padded.len(), rows.len());
    for (row, line) in rows.iter().zip(&padded) {
        let before: Vec<String> = row.split('|').map(ink).collect();
        let after: Vec<String> = line.split('|').map(ink).collect();
        assert_eq!(after.len(), before.len() + 2, "a border at each end");
        if !ink(row).chars().all(|c| matches!(c, '-' | '|')) {
            assert_eq!(after[1..=before.len()], before, "cells kept");
        }
    }
}

fn numbers(value: i64, by: i64) {
    let value = i128::from(value) * i128::from(by);
    let digits = value.unsigned_abs().to_string();
    let big = || BigDec::new(value < 0, digits.as_bytes());
    let show = |n: &BigDec| n.to_str(IntLimit::NONE).expect("no limit");
    assert_eq!(show(&big()), value.to_string());
    assert_eq!(big().to_i64(), i64::try_from(value).ok());
    let (mut up, mut down) = (big(), big());
    up.succ();
    down.pred();
    assert_eq!(
        (show(&up), show(&down)),
        ((value + 1).to_string(), (value - 1).to_string())
    );
    if by != 0 {
        let by = i128::from(by);
        let floor = value.div_euclid(by) - i128::from(by < 0 && value.rem_euclid(by) != 0);
        assert_eq!(
            show(&big().floor_div(by as i64)),
            floor.to_string(),
            "{value} // {by}"
        );
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((text, tail)) = data.split_last_chunk::<16>() else {
        return;
    };
    let text = String::from_utf8_lossy(text);
    let (a, b) = tail.split_at(8);
    let number = |bytes: &[u8]| i64::from_le_bytes(bytes.try_into().expect("eight bytes"));
    let (a, b) = (number(a), number(b));

    wrapping(&text, 1 + (a & 0x7f));
    padding(&text, (b & 7) as usize);
    numbers(a, b);

    for snob in [false, true] {
        let escaped = escape::escape_md_section(&text, snob);
        assert_eq!(
            escaped.replace('\\', ""),
            text.replace('\\', ""),
            "only backslashes are added"
        );
    }
    assert_eq!(
        escape::escape_md(&text).replace('\\', ""),
        text.replace('\\', "")
    );

    let (left, right) = text.split_once('\n').unwrap_or((&text, ""));
    let _ = urljoin::urljoin(left, right);
    assert_eq!(urljoin::urljoin("", &text).expect("no base"), text);
    let _ = entities::unescape(&text);
    let _ = writer::charref_text(left, snob_of(a), IntLimit::NONE);
    let _ = writer::entityref_text(left, snob_of(a), None);
    let _ = writer::numbering_start(Some(left), IntLimit::NONE);
    let rules = css::dumb_css_parser(&text).into_iter().collect();
    let style = css::element_style(Some(left), Some(right), &rules, &css::Props::new());
    let _ = writer::nest_count(&style, b, IntLimit::NONE);
});

fn snob_of(n: i64) -> bool {
    n & 1 == 1
}
