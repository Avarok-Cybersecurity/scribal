//! Which CPython `html.parser` the tokenizer reproduces. CPython changed the module in patch
//! releases and backported the changes to older lines, so html2text's output depends on the
//! interpreter. Each variant is one distinct behaviour, named after the first CPython tag that
//! shipped it; `Features` lists what sets it apart.

/// How `<![` opens a declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkedSections {
    /// Any `<![` is an SGML marked section (`_markupbase.parse_marked_section`).
    Any,
    /// Only `<![CDATA[` is a marked section; other `<![` are bogus comments.
    CdataOnly,
    /// `<![CDATA[` runs to the first `]]>`; other `<![` are bogus comments.
    CdataToClose,
}

/// The behaviours that differ between revisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Features {
    /// A start tag's attribute value may be followed by commas (`(?:\s*,)*`).
    pub comma_after_value: bool,
    /// Named references in attribute values are replaced only on an exact `html5` match.
    pub html5_attr_refs: bool,
    /// WHATWG scanning: comments close at `--!?>` or abruptly, tags end at `locatetagend`, ASCII
    /// whitespace only, RCDATA `title`/`textarea`, and incomplete markup at EOF is swallowed.
    pub whatwg_tags: bool,
    pub marked_sections: MarkedSections,
    /// `close()` flushes the buffered tail even inside a raw-text element.
    pub flush_in_cdata: bool,
    /// `xmp`, `iframe`, `noembed`, `noframes` and `plaintext` hold raw text.
    pub more_raw_text: bool,
    /// At EOF an unterminated `&#digits` or `&name` is reported as a reference.
    pub refs_at_eof: bool,
    /// `<!-->` and `<!--->` close a comment before any later `-->` is looked for.
    pub abrupt_comment_first: bool,
    /// `feed()` defers parsing until the input outgrows what the last pass left unconsumed.
    pub deferred_feed: bool,
    /// `_markupbase` reports errors through `error()`, which raises `NotImplementedError`.
    pub base_error: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Revision {
    V3_9_0,
    V3_9_2,
    V3_10_0,
    V3_10_19,
    V3_10_20,
    V3_10_21,
    V3_13_4,
    V3_13_6,
    V3_13_8,
    V3_13_10,
    V3_13_15,
}

const NONE: Features = Features {
    comma_after_value: false,
    html5_attr_refs: false,
    whatwg_tags: false,
    marked_sections: MarkedSections::Any,
    flush_in_cdata: false,
    more_raw_text: false,
    refs_at_eof: false,
    abrupt_comment_first: false,
    deferred_feed: false,
    base_error: false,
};

/// What 3.10.19 and 3.13.8 share: the WHATWG scanning with CDATA sections to `]]>`.
const WHATWG: Features = Features {
    whatwg_tags: true,
    marked_sections: MarkedSections::CdataToClose,
    flush_in_cdata: true,
    ..NONE
};

impl Revision {
    pub const ALL: [Revision; 11] = [
        Revision::V3_9_0,
        Revision::V3_9_2,
        Revision::V3_10_0,
        Revision::V3_10_19,
        Revision::V3_10_20,
        Revision::V3_10_21,
        Revision::V3_13_4,
        Revision::V3_13_6,
        Revision::V3_13_8,
        Revision::V3_13_10,
        Revision::V3_13_15,
    ];

    /// The CPython tag that first shipped this behaviour.
    pub const fn name(self) -> &'static str {
        match self {
            Revision::V3_9_0 => "3.9.0",
            Revision::V3_9_2 => "3.9.2",
            Revision::V3_10_0 => "3.10.0",
            Revision::V3_10_19 => "3.10.19",
            Revision::V3_10_20 => "3.10.20",
            Revision::V3_10_21 => "3.10.21",
            Revision::V3_13_4 => "3.13.4",
            Revision::V3_13_6 => "3.13.6",
            Revision::V3_13_8 => "3.13.8",
            Revision::V3_13_10 => "3.13.10",
            Revision::V3_13_15 => "3.13.15",
        }
    }

    pub fn from_name(name: &str) -> Option<Revision> {
        Revision::ALL.into_iter().find(|r| r.name() == name)
    }

    pub const fn features(self) -> Features {
        let html5_attr_refs = true;
        match self {
            Revision::V3_9_0 => Features {
                comma_after_value: true,
                base_error: true,
                ..NONE
            },
            Revision::V3_9_2 => Features {
                base_error: true,
                ..NONE
            },
            Revision::V3_10_0 => NONE,
            Revision::V3_10_19 => WHATWG,
            Revision::V3_10_20 => Features {
                more_raw_text: true,
                ..WHATWG
            },
            Revision::V3_10_21 => Features {
                more_raw_text: true,
                deferred_feed: true,
                ..WHATWG
            },
            Revision::V3_13_4 => Features {
                html5_attr_refs,
                marked_sections: MarkedSections::CdataOnly,
                flush_in_cdata: true,
                ..NONE
            },
            Revision::V3_13_6 => Features {
                html5_attr_refs,
                marked_sections: MarkedSections::CdataOnly,
                ..WHATWG
            },
            Revision::V3_13_8 => Features {
                html5_attr_refs,
                ..WHATWG
            },
            Revision::V3_13_10 => Features {
                html5_attr_refs,
                more_raw_text: true,
                refs_at_eof: true,
                ..WHATWG
            },
            Revision::V3_13_15 => Features {
                html5_attr_refs,
                more_raw_text: true,
                refs_at_eof: true,
                abrupt_comment_first: true,
                deferred_feed: true,
                ..WHATWG
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_behaviours_are_distinct() {
        for (i, r) in Revision::ALL.into_iter().enumerate() {
            assert_eq!(Revision::from_name(r.name()), Some(r));
            for other in &Revision::ALL[i + 1..] {
                assert_ne!(r.features(), other.features(), "{r:?} and {other:?}");
            }
        }
        assert_eq!(Revision::from_name("3.13.3"), None);
    }
}
