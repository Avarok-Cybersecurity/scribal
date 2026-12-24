//! Replays docs/spec/golden.jsonl against the core (the Python suite replays it again through
//! the extension). Set SCRIBAL_GOLDEN_DUMP=path to write every mismatch there.

mod common;

use scribal_core::{Converter, ErrorKind};
use std::collections::BTreeMap;

#[test]
fn golden_corpus_matches() {
    let cases = common::golden();
    let mut failures: BTreeMap<String, usize> = BTreeMap::new();
    let mut report = String::new();
    for c in &cases {
        let mut conv = Converter::new(c.settings.clone(), common::GOLDEN);
        let got =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| conv.handle(&c.html, None)));
        let ok = match (&got, &c.out, &c.error) {
            (Ok(Ok(text)), Some(want), _) => text == want,
            (Ok(Err(e)), None, Some(kind)) => kind == "IndexError" && e.kind == ErrorKind::Index,
            _ => false,
        };
        if !ok {
            *failures.entry(c.tag.clone()).or_default() += 1;
            report.push_str(&format!(
                "line {} [{}] {:?}\n  settings-diff: {:?}\n  want {:?}\n  got  {:?}\n",
                c.line,
                c.tag,
                c.html,
                settings_diff(&c.settings),
                c.out.as_deref().or(c.error.as_deref()),
                got.as_ref().map(|r| r.as_ref().map_err(|e| e.to_string())),
            ));
        }
    }
    if let Ok(path) = std::env::var("SCRIBAL_GOLDEN_DUMP") {
        std::fs::write(path, &report).expect("write dump");
    }
    let total: usize = failures.values().sum();
    assert!(
        total == 0,
        "{total} of {} golden cases differ: {failures:?}",
        cases.len()
    );
}

fn settings_diff(s: &scribal_core::Settings) -> String {
    let d = format!("{:?}", common::defaults());
    let g = format!("{s:?}");
    let dp: Vec<&str> = d.split(", ").collect();
    g.split(", ")
        .filter(|p| !dp.contains(p))
        .collect::<Vec<_>>()
        .join(", ")
}
