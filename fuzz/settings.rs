//! The settings of one run, read from the last bytes of the input, so that a seed is a plain HTML
//! file with seven characters after it.

use scribal_core::text::intlimit::IntLimit;
use scribal_core::{Revision, Settings};

pub const SETTINGS_BYTES: usize = 7;

pub fn settings(bytes: &[u8]) -> Settings {
    let bit = |n: usize| bytes[n / 8] >> (n % 8) & 1 == 1;
    Settings {
        body_width: match bytes[4] {
            0 => None,
            width => Some(i64::from(width) - 3),
        },
        baseurl: if bit(0) {
            "http://b/x?q#f".into()
        } else {
            String::new()
        },
        unicode_snob: bit(1),
        escape_snob: bit(2),
        links_each_paragraph: bit(3),
        inline_links: bit(4),
        protect_links: bit(5),
        wrap_links: bit(6),
        wrap_list_items: bit(7),
        wrap_tables: bit(8),
        google_doc: bit(9),
        ul_item_mark: if bit(10) { "-".into() } else { "*".into() },
        emphasis_mark: "_".into(),
        strong_mark: "**".into(),
        single_line_break: bit(11),
        use_automatic_links: bit(12),
        hide_strikethrough: bit(13),
        mark_code: bit(14),
        backquote_code_style: bit(15),
        pad_tables: bit(16),
        default_image_alt: if bit(17) {
            "image".into()
        } else {
            String::new()
        },
        open_quote: "\"".into(),
        close_quote: "\"".into(),
        include_sup_sub: bit(18),
        google_list_indent: i64::from(bytes[5] as i8),
        ignore_links: bit(19),
        ignore_mailto_links: bit(20),
        ignore_images: bit(21),
        images_as_html: bit(22),
        images_to_alt: bit(23),
        images_with_size: bit(24),
        ignore_emphasis: bit(25),
        bypass_tables: bit(26),
        ignore_tables: bit(27),
        skip_internal_links: bit(28),
        unifiable: None,
        int_limit: IntLimit {
            max_digits: if bit(29) { 640 } else { 0 },
            ..IntLimit::NONE
        },
    }
}

pub fn revision(bytes: &[u8]) -> Revision {
    Revision::ALL[usize::from(bytes[6]) % Revision::ALL.len()]
}
