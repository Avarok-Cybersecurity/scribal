//! scribal-core: an HTML tokenizer (a port of CPython's `html.parser`, in each revision CPython
//! shipped) and a writer that renders Markdown-structured text with the output of html2text
//! 2025.4.15. Pure: no I/O.
#![forbid(unsafe_code)]

pub mod error;
pub mod settings;
pub mod text;
pub mod tokenizer;
pub mod writer;

pub use error::{Error, ErrorKind, Result};
pub use settings::{Settings, WrapSettings};
pub use tokenizer::{Attr, Revision};
pub use writer::{Force, State};

use tokenizer::{Sink, Tokenizer};
use writer::Writer;

/// What a `tag_callback` did while it ran: the output calls it made, and whether it handled
/// the tag (returned exactly `True`).
#[derive(Debug, Default)]
pub struct HookOutcome {
    pub ops: Vec<Op>,
    pub handled: bool,
}

/// An output call made from inside a `tag_callback`.
#[derive(Clone, Debug)]
pub enum Op {
    O {
        data: String,
        puredata: bool,
        force: Force,
    },
    P,
    Pbr,
    SoftBr,
}

/// Called once per start and end tag when a `tag_callback` is set.
pub trait TagHook {
    fn tag(&mut self, tag: &str, attrs: &[Attr<'_>], start: bool) -> Result<HookOutcome>;
}

struct Events<'a, 'h> {
    w: &'a mut Writer,
    hook: Option<&'a mut (dyn TagHook + 'h)>,
}

impl Events<'_, '_> {
    fn tag(&mut self, tag: &str, attrs: &[Attr<'_>], start: bool) -> Result<()> {
        if let Some(hook) = self.hook.as_deref_mut() {
            let outcome = hook.tag(tag, attrs, start)?;
            for op in outcome.ops {
                self.w.apply(op);
            }
            if outcome.handled {
                return Ok(());
            }
        }
        self.w.handle_tag(tag, attrs, start)
    }
}

impl Sink for Events<'_, '_> {
    fn start_tag(&mut self, tag: &str, attrs: &[Attr<'_>]) -> Result<()> {
        self.tag(tag, attrs, true)
    }
    fn end_tag(&mut self, tag: &str) -> Result<()> {
        self.tag(tag, &[], false)
    }
    fn data(&mut self, text: &str) -> Result<()> {
        self.w.handle_data(text, false);
        Ok(())
    }
    fn charref(&mut self, name: &str) -> Result<()> {
        let text = writer::charref_text(name, self.w.s.unicode_snob, self.w.s.int_limit)?;
        self.w.handle_data(&text, true);
        Ok(())
    }
    fn entityref(&mut self, name: &str) -> Result<()> {
        let text = writer::entityref_text(name, self.w.s.unicode_snob, self.w.s.unifiable.as_ref());
        self.w.handle_data(&text, true);
        Ok(())
    }
}

/// One `HTML2Text` instance's tokenizer and renderer state.
pub struct Converter {
    revision: Revision,
    tok: Tokenizer,
    w: Writer,
}

impl Converter {
    /// A converter reproducing html2text on a CPython whose `html.parser` is `revision`.
    pub fn new(settings: Settings, revision: Revision) -> Self {
        Converter {
            revision,
            tok: Tokenizer::new(revision),
            w: Writer::new(settings),
        }
    }

    pub fn settings(&self) -> &Settings {
        &self.w.s
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.w.set_settings(settings);
    }

    /// `HTML2Text.feed`.
    pub fn feed(&mut self, data: &str, hook: Option<&mut dyn TagHook>) -> Result<()> {
        let mut ev = Events {
            w: &mut self.w,
            hook,
        };
        if data.contains("</' + 'script>") {
            let data = data.replace("</' + 'script>", "</ignore>");
            self.tok.feed(&data, &mut ev)
        } else {
            self.tok.feed(data, &mut ev)
        }
    }

    /// `HTML2Text.close` (the parser's).
    pub fn close(&mut self, hook: Option<&mut dyn TagHook>) -> Result<()> {
        let mut ev = Events {
            w: &mut self.w,
            hook,
        };
        self.tok.close(&mut ev)
    }

    /// `HTML2Text.finish`: close the parser and return the raw text.
    pub fn finish(&mut self, hook: Option<&mut dyn TagHook>) -> Result<String> {
        self.close(hook)?;
        Ok(self.w.finish_output())
    }

    /// `finish` for an `out` callback: close, flush, and return every piece not yet taken.
    pub fn finish_pieces(&mut self, hook: Option<&mut dyn TagHook>) -> Result<Vec<String>> {
        self.close(hook)?;
        self.w.finish_flush();
        Ok(self.w.take_pieces())
    }

    /// `HTML2Text.handle`: feed the data, then an empty string (which gives the tokenizer one
    /// more pass over any held-back tail), finish, wrap and (with `pad_tables`) pad.
    pub fn handle(&mut self, data: &str, mut hook: Option<&mut dyn TagHook>) -> Result<String> {
        self.feed(data, hook.as_mut().map(|h| &mut **h as &mut dyn TagHook))?;
        self.feed("", hook.as_mut().map(|h| &mut **h as &mut dyn TagHook))?;
        let raw = self.finish(hook)?;
        self.postprocess(&raw)
    }

    /// The wrapping and padding stages applied to raw text.
    pub fn postprocess(&self, raw: &str) -> Result<String> {
        let wrapped = text::optwrap::optwrap(raw, &self.w.s.wrap())?;
        if self.w.s.pad_tables {
            text::pad::pad_tables_in_text(&wrapped, 1)
        } else {
            Ok(wrapped)
        }
    }

    /// `HTMLParser.reset`: drop buffered input and leave CDATA mode; rendering state stays.
    pub fn reset_parser(&mut self) {
        self.tok = Tokenizer::new(self.revision);
    }

    /// Record output piece boundaries (for an `out` callback).
    /// A read-only view of renderer state that html2text exposes as instance attributes.
    pub fn state(&self) -> State<'_> {
        self.w.state()
    }

    pub fn record_pieces(&mut self, on: bool) {
        self.w.record_pieces(on);
    }

    /// Take the output written so far, split into the pieces `out` would have received.
    pub fn take_pieces(&mut self) -> Vec<String> {
        self.w.take_pieces()
    }

    /// Apply one output call (`o`, `p`, `pbr`, `soft_br`) made from Python.
    pub fn apply(&mut self, op: Op) {
        self.w.apply(op);
    }

    /// One tag event from outside the tokenizer (`handle_tag` called directly).
    pub fn tag_event(
        &mut self,
        tag: &str,
        attrs: &[Attr<'_>],
        start: bool,
        hook: Option<&mut dyn TagHook>,
    ) -> Result<()> {
        Events {
            w: &mut self.w,
            hook,
        }
        .tag(tag, attrs, start)
    }

    /// `handle_charref(name)` called directly.
    pub fn charref_event(&mut self, name: &str) -> Result<()> {
        Events {
            w: &mut self.w,
            hook: None,
        }
        .charref(name)
    }

    /// `handle_entityref(name)` called directly.
    pub fn entityref_event(&mut self, name: &str) -> Result<()> {
        Events {
            w: &mut self.w,
            hook: None,
        }
        .entityref(name)
    }

    /// Feed one text event directly (`handle_data(data, entity_char)`).
    pub fn data_event(&mut self, data: &str, entity_char: bool) {
        self.w.handle_data(data, entity_char);
    }
}
