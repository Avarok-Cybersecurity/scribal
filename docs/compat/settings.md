# Compatibility: settings

This page lists the 35 `HTML2Text` settings, where each default comes from, and whether
scribal matches it.

Every setting is a plain instance attribute and starts at the same default as in html2text.
A default taken from `config` is read when the instance is created, so changing a `config`
constant first changes the default, as it does in html2text. Each call to `handle`, `feed` or
`finish` reads all 35 values once and passes them to the Rust core. One table,
`scribal._settings.SETTINGS`, lists them for the class, the CLI and the extension module.
`decode_errors` is not a setting in either library. It exists only as
`config.DECODE_ERRORS` and the `--decode-errors` flag.

| Setting | Default | Status |
|---|---|---|
| `body_width` | `config.BODY_WIDTH` | same |
| `baseurl` | `''` | same |
| `unicode_snob` | `config.UNICODE_SNOB` | same |
| `escape_snob` | `config.ESCAPE_SNOB` | same |
| `links_each_paragraph` | `config.LINKS_EACH_PARAGRAPH` | same |
| `inline_links` | `config.INLINE_LINKS` | same |
| `protect_links` | `config.PROTECT_LINKS` | same |
| `wrap_links` | `config.WRAP_LINKS` | same |
| `wrap_list_items` | `config.WRAP_LIST_ITEMS` | same |
| `wrap_tables` | `config.WRAP_TABLES` | same |
| `google_doc` | `False` | same |
| `ul_item_mark` | `'*'` | same |
| `emphasis_mark` | `'_'` | same |
| `strong_mark` | `'**'` | same |
| `single_line_break` | `config.SINGLE_LINE_BREAK` | same |
| `use_automatic_links` | `config.USE_AUTOMATIC_LINKS` | same |
| `hide_strikethrough` | `False` | same |
| `mark_code` | `config.MARK_CODE` | same |
| `backquote_code_style` | `config.BACKQUOTE_CODE_STYLE` | same |
| `pad_tables` | `config.PAD_TABLES` | same |
| `default_image_alt` | `config.DEFAULT_IMAGE_ALT` | same |
| `open_quote` | `config.OPEN_QUOTE` | same |
| `close_quote` | `config.CLOSE_QUOTE` | same |
| `include_sup_sub` | `config.INCLUDE_SUP_SUB` | same |
| `google_list_indent` | `config.GOOGLE_LIST_INDENT` | same |
| `ignore_links` | `config.IGNORE_ANCHORS` | same |
| `ignore_mailto_links` | `config.IGNORE_MAILTO_LINKS` | same |
| `ignore_images` | `config.IGNORE_IMAGES` | same |
| `images_as_html` | `config.IMAGES_AS_HTML` | same |
| `images_to_alt` | `config.IMAGES_TO_ALT` | same |
| `images_with_size` | `config.IMAGES_WITH_SIZE` | same |
| `ignore_emphasis` | `config.IGNORE_EMPHASIS` | same |
| `bypass_tables` | `config.BYPASS_TABLES` | same |
| `ignore_tables` | `config.IGNORE_TABLES` | same |
| `skip_internal_links` | `config.SKIP_INTERNAL_LINKS` | same |
