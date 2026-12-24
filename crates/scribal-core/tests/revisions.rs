//! Each CPython `html.parser` revision against html2text's output on an interpreter that ships
//! it, for documents the revisions read differently (tests/probes.py, recorded into
//! tests/data/revision_probes.json by scripts/record-revision-probes.py).

mod common;

use scribal_core::{Converter, Revision};
use serde_json::Value;

fn fixture() -> serde_json::Map<String, Value> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/data/revision_probes.json"
    );
    let text = std::fs::read_to_string(path).expect("revision_probes.json is readable");
    match serde_json::from_str(&text).expect("valid JSON") {
        Value::Object(map) => map,
        _ => panic!("the fixture is an object keyed by revision"),
    }
}

fn convert(revision: Revision, html: &str) -> String {
    match Converter::new(common::defaults(), revision).handle(html, None) {
        Ok(text) => text,
        Err(e) => format!("!!{e}"),
    }
}

#[test]
fn every_recorded_revision_reproduces_html2text() {
    let mut failures = Vec::new();
    for (name, entry) in fixture() {
        let revision = Revision::from_name(&name).expect("a known revision");
        for case in entry["cases"].as_array().expect("cases") {
            let html = case["html"].as_str().expect("html");
            let want = case["out"].as_str().expect("out");
            let got = convert(revision, html);
            if got != want {
                failures.push(format!("{name} {html:?}\n  want {want:?}\n  got  {got:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_fixture_tells_each_recorded_revision_apart() {
    let map = fixture();
    let outputs: Vec<(&String, Vec<&str>)> = map
        .iter()
        .map(|(name, e)| {
            let cases = e["cases"].as_array().expect("cases");
            (
                name,
                cases
                    .iter()
                    .map(|c| c["out"].as_str().expect("out"))
                    .collect(),
            )
        })
        .collect();
    for (i, (a, out_a)) in outputs.iter().enumerate() {
        for (b, out_b) in &outputs[i + 1..] {
            assert_ne!(out_a, out_b, "the probes do not distinguish {a} from {b}");
        }
    }
    let unrecorded: Vec<&str> = Revision::ALL
        .iter()
        .map(|r| r.name())
        .filter(|n| !map.contains_key(*n))
        .collect();
    // 3.9.0 and 3.9.1 have no interpreter build to record with (see docs/COMPAT.md).
    assert_eq!(unrecorded, ["3.9.0"]);
}
