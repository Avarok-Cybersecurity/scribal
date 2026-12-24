# Compatibility: config, utils and elements

This page lists the `config` constants and the `utils` and `elements` names, and whether
scribal matches each one. The constants have the same values, except that four VERBOSE
regular expressions carry their own comments. html2text also reads its patterns,
`BOLD_TEXT_STYLE_VALUES` and `TABLE_MARKER_FOR_PAD` while it converts, so changing them
changes its output. scribal's core has its own copies, so in scribal only the setting
defaults and `UNIFIABLE` take effect when changed. The `utils` functions call the
Rust core, and `tests/test_differential_utils.py` compares each of them, and every `config`
constant, with html2text.

## config

| Name | Status |
|---|---|
| `config.BACKQUOTE_CODE_STYLE` | same |
| `config.BODY_WIDTH` | same |
| `config.BOLD_TEXT_STYLE_VALUES` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.BYPASS_TABLES` | same |
| `config.CLOSE_QUOTE` | same |
| `config.DECODE_ERRORS` | same |
| `config.DEFAULT_IMAGE_ALT` | same |
| `config.ESCAPE_SNOB` | same |
| `config.GOOGLE_LIST_INDENT` | same |
| `config.IGNORE_ANCHORS` | same |
| `config.IGNORE_EMPHASIS` | same |
| `config.IGNORE_IMAGES` | same |
| `config.IGNORE_MAILTO_LINKS` | same |
| `config.IGNORE_TABLES` | same |
| `config.IMAGES_AS_HTML` | same |
| `config.IMAGES_TO_ALT` | same |
| `config.IMAGES_WITH_SIZE` | same |
| `config.INCLUDE_SUP_SUB` | same |
| `config.INLINE_LINKS` | same |
| `config.LINKS_EACH_PARAGRAPH` | same |
| `config.MARK_CODE` | same |
| `config.OPEN_QUOTE` | same |
| `config.PAD_TABLES` | same |
| `config.PROTECT_LINKS` | same |
| `config.RE_LINK` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_BACKSLASH_MATCHER` | differs: same flags and matches; the comments inside the VERBOSE `.pattern` are worded differently; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_CHARS_MATCHER` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_CHARS_MATCHER_ALL` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_DASH_MATCHER` | differs: same flags and matches; the comments inside the VERBOSE `.pattern` are worded differently; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_DOT_MATCHER` | differs: same flags and matches; the comments inside the VERBOSE `.pattern` are worded differently; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_MD_PLUS_MATCHER` | differs: same flags and matches; the comments inside the VERBOSE `.pattern` are worded differently; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_ORDERED_LIST_MATCHER` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_SLASH_CHARS` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_SPACE` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_TABLE` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.RE_UNORDERED_LIST_MATCHER` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.SINGLE_LINE_BREAK` | same |
| `config.SKIP_INTERNAL_LINKS` | same |
| `config.TABLE_MARKER_FOR_PAD` | differs: same value; changing it at run time has no effect (the Rust core keeps its own copy) |
| `config.UNICODE_SNOB` | same |
| `config.UNIFIABLE` | same: read on every call, so changing it changes how named entities are written; creating an `HTML2Text` points `nbsp` at the placeholder |
| `config.USE_AUTOMATIC_LINKS` | same |
| `config.WRAP_LINKS` | same |
| `config.WRAP_LIST_ITEMS` | same |
| `config.WRAP_TABLES` | same |

## utils

| Name | Status |
|---|---|
| `utils.control_character_replacements` | same |
| `utils.dumb_css_parser` | same |
| `utils.dumb_property_dict` | same |
| `utils.element_style` | same |
| `utils.escape_md` | same |
| `utils.escape_md_section` | same |
| `utils.google_fixed_width_font` | same |
| `utils.google_has_height` | same |
| `utils.google_list_style` | same |
| `utils.google_text_emphasis` | same |
| `utils.hn` | same |
| `utils.list_numbering_start` | same |
| `utils.pad_tables_in_text` | same |
| `utils.reformat_table` | same |
| `utils.skipwrap` | same |
| `utils.unifiable_n` | same |

## elements

| Name | Status |
|---|---|
| `elements.AnchorElement(attrs, count, outcount)` | same |
| `elements.ListElement(name, num)` | same |
