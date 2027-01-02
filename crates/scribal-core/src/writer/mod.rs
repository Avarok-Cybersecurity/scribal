//! The writer: turns tokenizer events into raw Markdown-structured text, following the
//! rendering rules of the specification (docs/spec/03-*.md to 05b-escaping.md).

mod data;
mod emit;
mod gdoc;
mod inline;
mod links;
mod lists;
mod pre;
mod tables;
mod tags;

use crate::settings::Settings;

/// Renderer state that html2text exposes as instance attributes of the same names.
#[derive(Clone, Copy, Debug)]
pub struct State<'a> {
    pub abbr_title: Option<&'a str>,
    pub abbr_data: Option<&'a str>,
    /// `(abbreviation, title)` in first-seen order.
    pub abbr_list: &'a [(String, String)],
    pub acount: usize,
    pub outcount: usize,
}
use crate::text::css::Props;

pub use emit::Force;
pub use links::Anchor;

/// Placeholder written for `&nbsp;` so that it neither collapses nor counts as whitespace;
/// `finish` replaces it.
pub const NBSP_PLACEHOLDER: &str = "&nbsp_place_holder;";

/// One open list: its tag name and the last number used.
#[derive(Clone, Debug)]
pub struct ListEl {
    pub name: &'static str,
    pub num: crate::text::bigdec::BigDec,
}

/// The google_doc style stack entry: tag name, its style and whether it was a start tag.
#[derive(Clone, Debug)]
struct StyledTag {
    style: Props,
}

/// All renderer state. It persists across `handle` calls on one instance, as the interface
/// requires; only the collected output is taken by `finish`.
pub struct Writer {
    pub(crate) s: Settings,
    pub(crate) out: String,
    pub(crate) piece_ends: Option<Vec<usize>>,
    quiet: i64,
    style: i64,
    p_p: u8,
    start: bool,
    space: bool,
    last_was_nl: bool,
    br_toggle: bool,
    /// Blockquote depth; a stray end tag makes it negative, as in html2text.
    blockquote: i64,
    pre: bool,
    startpre: bool,
    code: bool,
    pre_prefix: String,
    lists: Vec<ListEl>,
    ref_index: std::collections::HashMap<(String, Option<String>), usize>,
    quote: bool,
    last_piece_start: usize,
    last_was_list: bool,
    list_code_indent: String,
    inheader: bool,
    current_tag: String,
    astack: Vec<Option<links::OpenLink>>,
    refs: Vec<Anchor>,
    acount: usize,
    outcount: usize,
    maybe_automatic_link: Option<String>,
    empty_link: bool,
    abbr_title: Option<String>,
    abbr_data: Option<String>,
    abbr_list: Vec<(String, String)>,
    preceding_data: String,
    stressed: bool,
    preceding_stressed: bool,
    drop_white_space: i64,
    table_start: bool,
    td_count: usize,
    split_next_td: bool,
    style_def: std::collections::HashMap<String, Props>,
    tag_stack: Vec<StyledTag>,
    emphasis: i64,
}

impl Writer {
    pub fn new(s: Settings) -> Self {
        Writer {
            s,
            out: String::new(),
            piece_ends: None,
            quiet: 0,
            style: 0,
            p_p: 0,
            start: true,
            space: false,
            last_was_nl: false,
            br_toggle: false,
            blockquote: 0,
            pre: false,
            startpre: false,
            code: false,
            pre_prefix: String::new(),
            lists: Vec::new(),
            ref_index: std::collections::HashMap::new(),
            quote: false,
            last_piece_start: 0,
            last_was_list: false,
            list_code_indent: String::new(),
            inheader: false,
            current_tag: String::new(),
            astack: Vec::new(),
            refs: Vec::new(),
            acount: 0,
            outcount: 0,
            maybe_automatic_link: None,
            empty_link: false,
            abbr_title: None,
            abbr_data: None,
            abbr_list: Vec::new(),
            preceding_data: String::new(),
            stressed: false,
            preceding_stressed: false,
            drop_white_space: 0,
            table_start: false,
            td_count: 0,
            split_next_td: false,
            style_def: std::collections::HashMap::new(),
            tag_stack: Vec::new(),
            emphasis: 0,
        }
    }

    pub fn set_settings(&mut self, s: Settings) {
        self.s = s;
    }

    /// Record piece boundaries for an `out` callback (or stop recording).
    pub fn state(&self) -> State<'_> {
        State {
            abbr_title: self.abbr_title.as_deref(),
            abbr_data: self.abbr_data.as_deref(),
            abbr_list: &self.abbr_list,
            acount: self.acount,
            outcount: self.outcount,
        }
    }

    pub fn record_pieces(&mut self, on: bool) {
        match (on, self.piece_ends.is_some()) {
            (true, false) => {
                let mut ends = Vec::new();
                if !self.out.is_empty() {
                    ends.push(self.out.len());
                }
                self.piece_ends = Some(ends);
            }
            (false, true) => self.piece_ends = None,
            _ => {}
        }
    }
}

/// Last value of attribute `name` (Python's `dict(attrs)` keeps the last duplicate).
pub fn attr<'a>(attrs: &'a [crate::tokenizer::Attr<'_>], name: &str) -> Option<Option<&'a str>> {
    attrs
        .iter()
        .rev()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_deref())
}

pub use data::{charref as charref_text, entityref as entityref_text};
pub use data::{control_replacement, unifiable, unifiable_n, UNIFIABLE_NAMES};
pub use lists::{nest_count, numbering_start};

impl Writer {
    pub(crate) fn apply(&mut self, op: crate::Op) {
        match op {
            crate::Op::O {
                data,
                puredata,
                force,
            } => self.o(&data, puredata, force),
            crate::Op::P => self.p(),
            crate::Op::Pbr => self.pbr(),
            crate::Op::SoftBr => self.soft_br(),
        }
    }

    /// The output so far as the pieces an `out` callback receives (the no-break-space
    /// placeholder is left in them, as html2text leaves it).
    pub(crate) fn take_pieces(&mut self) -> Vec<String> {
        let text = std::mem::take(&mut self.out);
        let ends = self
            .piece_ends
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default();
        let mut start = 0;
        ends.into_iter()
            .map(|end| {
                let piece = text[start..end].to_owned();
                start = end;
                piece
            })
            .collect()
    }
}
