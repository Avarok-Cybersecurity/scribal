# Compatibility: command-line interface

This page lists every flag and argument of the `html2text` command and its `scribal`
equivalent. The flag names, the argparse `dest` names, the help text, the defaults, the
registration order (so `--help` is laid out the same way), the exit codes and the error text
are all the same. The 70 cases in `docs/spec/cli.jsonl` check them.

| Flags | `dest` | Effect | Status |
|---|---|---|---|
| `--default-image-alt` | `default_image_alt` | sets `default_image_alt` | same |
| `--pad-tables` | `pad_tables` | `pad_tables = True` | same |
| `--no-wrap-links` | `wrap_links` | `wrap_links = False` | same |
| `--wrap-list-items` | `wrap_list_items` | `wrap_list_items = True` | same |
| `--wrap-tables` | `wrap_tables` | `wrap_tables = True` | same |
| `--ignore-emphasis` | `ignore_emphasis` | `ignore_emphasis = True` | same |
| `--reference-links` | `inline_links` | `inline_links = False` | same |
| `--ignore-links` | `ignore_links` | `ignore_links = True` | same |
| `--ignore-mailto-links` | `ignore_mailto_links` | `ignore_mailto_links = True` | same |
| `--protect-links` | `protect_links` | `protect_links = True` | same |
| `--ignore-images` | `ignore_images` | `ignore_images = True` | same |
| `--images-as-html` | `images_as_html` | `images_as_html = True` | same |
| `--images-to-alt` | `images_to_alt` | `images_to_alt = True` | same |
| `--images-with-size` | `images_with_size` | `images_with_size = True` | same |
| `-g`, `--google-doc` | `google_doc` | `google_doc = True` | same |
| `-d`, `--dash-unordered-list` | `ul_style_dash` | `ul_item_mark = '-'` | same |
| `-e`, `--asterisk-emphasis` | `em_style_asterisk` | `emphasis_mark = '*'`, `strong_mark = '__'` | same |
| `-b`, `--body-width` | `body_width` | sets `body_width` | same |
| `-i`, `--google-list-indent` | `list_indent` | sets `google_list_indent` | same |
| `-s`, `--hide-strikethrough` | `hide_strikethrough` | `hide_strikethrough = True` | same |
| `--escape-all` | `escape_snob` | `escape_snob = True` | same |
| `--bypass-tables` | `bypass_tables` | `bypass_tables = True` | same |
| `--ignore-tables` | `ignore_tables` | `ignore_tables = True` | same |
| `--single-line-break` | `single_line_break` | `single_line_break = True` | same |
| `--unicode-snob` | `unicode_snob` | `unicode_snob = True` | same |
| `--no-automatic-links` | `use_automatic_links` | `use_automatic_links = False` | same |
| `--no-skip-internal-links` | `skip_internal_links` | `skip_internal_links = False` | same |
| `--links-after-para` | `links_each_paragraph` | `links_each_paragraph = True` | same |
| `--mark-code` | `mark_code` | `mark_code = True` | same |
| `--backquote-code-style` | `backquote_code_style` | `backquote_code_style = True` | same |
| `--decode-errors` | `decode_errors` | decode error handler (`config.DECODE_ERRORS`) | same |
| `--open-quote` | `open_quote` | sets `open_quote` | same |
| `--close-quote` | `close_quote` | sets `close_quote` | same |
| `--include-sup-sub` | `include_sup_sub` | `include_sup_sub = True` | same |
| `-h`, `--help` | — | help text, exit 0 | same |
| `--version` | — | prints `2025.4.15`, exit 0 | same |
| `filename` | `filename` | file read in binary; missing or `-` reads stdin | same |
| `encoding` | `encoding` | codec for the input bytes, default `utf-8` | same |
| program name | — | usage and error lines say `scribal`, not `html2text` | differs |
