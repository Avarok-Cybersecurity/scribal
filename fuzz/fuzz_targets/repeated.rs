//! A short fragment many times over: the time grows with the length, so a quarter of a megabyte is
//! done long before the run's time limit for one input, whatever the fragment.
//!
//! Left out are the tags whose text grows with their depth, as html2text's does: a quote inside a
//! hundred quotes begins each line with a hundred marks. So are the `html.parser` revisions that
//! search the whole rest of the text again at every tag nobody closed; CPython mended that in 2025.
#![no_main]
use libfuzzer_sys::{fuzz_target, Corpus};
use scribal_core::Converter;

#[path = "../settings.rs"]
mod settings;
use settings::{revision, settings, SETTINGS_BYTES};

const LENGTH: usize = 256 * 1024;
const DEEPER_IS_LONGER: [&str; 5] = ["<blockquote", "<li", "<dd", "style=", "class="];

fuzz_target!(|data: &[u8]| -> Corpus {
    let Some((fragment, tail)) = data.split_last_chunk::<SETTINGS_BYTES>() else {
        return Corpus::Reject;
    };
    let fragment = String::from_utf8_lossy(fragment);
    let lower = fragment.to_lowercase();
    if !(1..=64).contains(&fragment.len()) || DEEPER_IS_LONGER.iter().any(|t| lower.contains(t)) {
        return Corpus::Reject;
    }
    let revision = revision(tail);
    if !revision.features().whatwg_tags {
        return Corpus::Reject;
    }
    let html = fragment.repeat(LENGTH / fragment.len());
    if let Ok(text) = Converter::new(settings(tail), revision).handle(&html, None) {
        assert!(
            text.len() < 64 * LENGTH,
            "{} bytes from {}",
            text.len(),
            html.len()
        );
    }
    Corpus::Keep
});
