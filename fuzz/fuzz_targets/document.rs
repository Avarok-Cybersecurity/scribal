//! Any HTML under any settings: converted or refused, never a panic, a hang or a huge output.
//! `handle` equals its stages run one by one, and a `tag_callback` that declines every tag changes
//! nothing.
//!
//! The settings are read from the end of the input (`settings.rs`).
#![no_main]
use libfuzzer_sys::fuzz_target;
use scribal_core::text::{optwrap::optwrap, pad::pad_tables_in_text};
use scribal_core::{Attr, Converter, HookOutcome, Result, Revision, Settings, TagHook};

#[path = "../settings.rs"]
mod settings;
use settings::{revision, settings, SETTINGS_BYTES};

/// A callback that looks at each tag and leaves it to the converter.
struct Declines;

impl TagHook for Declines {
    fn tag(&mut self, _: &str, _: &[Attr<'_>], _: bool) -> Result<HookOutcome> {
        Ok(HookOutcome::default())
    }
}

fn staged(html: &str, settings: &Settings, revision: Revision) -> Result<String> {
    let mut converter = Converter::new(settings.clone(), revision);
    converter.feed(html, None)?;
    converter.feed("", None)?;
    let wrapped = optwrap(&converter.finish(None)?, &settings.wrap())?;
    if settings.pad_tables {
        pad_tables_in_text(&wrapped, 1)
    } else {
        Ok(wrapped)
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((html, tail)) = data.split_last_chunk::<SETTINGS_BYTES>() else {
        return;
    };
    let html = String::from_utf8_lossy(html);
    let (settings, revision) = (settings(tail), revision(tail));

    let text = Converter::new(settings.clone(), revision).handle(&html, None);
    let by_stages = staged(&html, &settings, revision);
    let observed = Converter::new(settings, revision).handle(&html, Some(&mut Declines));
    match text {
        Ok(text) => {
            assert_eq!(
                text,
                by_stages.expect("the stages accept what handle accepts")
            );
            assert_eq!(
                text,
                observed.expect("a callback that declines refuses nothing")
            );
        }
        Err(error) => {
            assert_eq!(
                error.kind,
                by_stages.expect_err("the stages refuse it too").kind
            );
            assert_eq!(
                error.kind,
                observed
                    .expect_err("with a callback it is refused too")
                    .kind
            );
        }
    }
});
