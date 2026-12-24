# 02 — Command-line interface

Two entry points run the same function `html2text.cli:main()`: the console script `html2text`
and `python -m html2text`. The usage line names the program `html2text` for the script and
`__main__.py` for `-m`. Apart from that, output and behaviour are identical. The CLI is
built with `argparse` (stdlib), so argparse's standard behaviours apply: `--flag=value`
and `--flag value` both work, unique prefixes of long options are accepted (`--body` means
`--body-width`), and option order does not matter.

## Synopsis

`html2text [options] [filename [encoding]]`

- `filename` (optional, default `None`): the HTML file to read **in binary**. When it is
  missing **or `-`**, raw bytes are read from standard input.
- `encoding` (optional, default `utf-8`): the codec used to decode the bytes.
- Decoding is `bytes.decode(encoding, decode_errors)`. No BOM is stripped (`utf-8`, not
  `utf-8-sig`), so a UTF-8 BOM stays at the start of the text.
- The converted text goes to stdout as UTF-8, exactly what `HTML2Text.handle()` returns
  with the mapped settings. Nothing else is printed. There is no extra trailing newline
  beyond what `handle` returns.

## Flags, defaults and setting mapping

Defaults are argparse defaults. The CLI applies each value to the `HTML2Text` instance
before calling `handle()`.

| Flag | Argument | Default | Sets |
|---|---|---|---|
| `-h`, `--help` | — | — | prints help, exit 0 |
| `--default-image-alt` | `DEFAULT_IMAGE_ALT` | `''` | `default_image_alt` |
| `--pad-tables` | — | off | `pad_tables = True` |
| `--no-wrap-links` | — | off | `wrap_links = False`. It does **not** turn on reference links, despite docs/usage.md |
| `--wrap-list-items` | — | off | `wrap_list_items = True` |
| `--wrap-tables` | — | off | `wrap_tables = True` |
| `--ignore-emphasis` | — | off | `ignore_emphasis = True` |
| `--reference-links` | — | off | `inline_links = False` |
| `--ignore-links` | — | off | `ignore_links = True` |
| `--ignore-mailto-links` | — | off | `ignore_mailto_links = True` |
| `--protect-links` | — | off | `protect_links = True` |
| `--ignore-images` | — | off | `ignore_images = True` |
| `--images-as-html` | — | off | `images_as_html = True` |
| `--images-to-alt` | — | off | `images_to_alt = True` |
| `--images-with-size` | — | off | `images_with_size = True` |
| `-g`, `--google-doc` | — | off | `google_doc = True` |
| `-d`, `--dash-unordered-list` | — | off | `ul_item_mark = '-'` |
| `-e`, `--asterisk-emphasis` | — | off | `emphasis_mark = '*'` **and** `strong_mark = '__'` (`<b>x</b> <em>y</em>` → `__x__ *y*`) |
| `-b`, `--body-width` | `BODY_WIDTH` (int) | `78` | `body_width` (`0` = no wrap. A negative value makes conversion raise `ValueError`, exit 1) |
| `-i`, `--google-list-indent` | `LIST_INDENT` (int) | `36` | `google_list_indent` |
| `-s`, `--hide-strikethrough` | — | off | `hide_strikethrough = True` |
| `--escape-all` | — | off | `escape_snob = True` |
| `--bypass-tables` | — | off | `bypass_tables = True` |
| `--ignore-tables` | — | off | `ignore_tables = True` |
| `--single-line-break` | — | off | `single_line_break = True` (visible only with `-b 0`) |
| `--unicode-snob` | — | off | `unicode_snob = True` |
| `--no-automatic-links` | — | off | `use_automatic_links = False` |
| `--no-skip-internal-links` | — | off | `skip_internal_links = False` |
| `--links-after-para` | — | off | `links_each_paragraph = True` |
| `--mark-code` | — | off | `mark_code = True` |
| `--backquote-code-style` | — | off | `backquote_code_style = True` |
| `--decode-errors` | `DECODE_ERRORS` | `strict` | error handler for decoding the input (any registered codec error handler name) |
| `--open-quote` | `OPEN_QUOTE` | `"` | `open_quote` |
| `--close-quote` | `CLOSE_QUOTE` | `"` | `close_quote` |
| `--version` | — | — | prints `2025.4.15` and a newline, exit 0 |
| `--include-sup-sub` | — | off | `include_sup_sub = True` |

That is 34 conversion flags plus `-h` and `--version`. argparse `dest` names, which show up
in error messages: `default_image_alt`, `pad_tables`, `wrap_links`, `wrap_list_items`,
`wrap_tables`, `ignore_emphasis`, `inline_links`, `ignore_links`, `ignore_mailto_links`,
`protect_links`, `ignore_images`, `images_as_html`, `images_to_alt`, `images_with_size`,
`google_doc`, `ul_style_dash`, `em_style_asterisk`, `body_width`, `list_indent`,
`hide_strikethrough`, `escape_snob`, `bypass_tables`, `ignore_tables`, `single_line_break`,
`unicode_snob`, `use_automatic_links`, `skip_internal_links`, `links_each_paragraph`,
`mark_code`, `backquote_code_style`, `decode_errors`, `open_quote`, `close_quote`,
`filename`, `encoding`, `include_sup_sub`. The options were registered in that order, with
`--version` between `--close-quote` and the positionals, and `--include-sup-sub` last. That
order decides the help layout.

## Exit codes and errors

| Situation | stdout | stderr (last line) | exit |
|---|---|---|---|
| success | converted text | — | 0 |
| `--help`, `-h`, `--version` | help / `2025.4.15` | — | 0 |
| unknown option, bad int for `-b`/`-i`, missing option argument, a third positional | — | argparse usage block, then `html2text: error: ...` (e.g. `unrecognized arguments: --bogus`, `argument -b/--body-width: invalid int value: 'x'`, `argument -b/--body-width: expected one argument`, `unrecognized arguments: c`) | 2 |
| bytes not valid in `encoding` with `strict` handler | the line `\x1b[93mWarning:\x1b[0m Use the \x1b[92m--decode-errors=ignore\x1b[0m flag.` (ANSI colours, printed to **stdout**) | uncaught `UnicodeDecodeError` traceback, e.g. `UnicodeDecodeError: 'utf-8' codec can't decode byte 0xe9 in position 6: invalid continuation byte` | 1 |
| unknown encoding name | — | traceback ending `LookupError: unknown encoding: nosuchenc` | 1 |
| unknown `--decode-errors` handler (only raised when decoding actually hits a bad byte) | — | traceback ending `LookupError: unknown error handler name 'bogus'` | 1 |
| missing file | — | traceback ending `FileNotFoundError: [Errno 2] No such file or directory: 'nonexist.html'` | 1 |
| `-b -1` | — | traceback ending `ValueError: invalid width -1 (must be > 0)` | 1 |

Other uncaught exceptions also end with a Python traceback and exit status 1. Empty input
(an empty file, or empty stdin) prints `"\n\n"`, as `handle("")` does.

`cli.jsonl` holds one JSON object per run: `args`, `stdin` (text, sent UTF-8 encoded),
`stdout`, `exit`, `stderr_last_line`, and `files_base64`. That last field maps every input
file named in `args` (as `clifiles/<name>`, relative to the working directory) to its exact
bytes in base64, so a harness can recreate the files before running the case.

## Exact help text

At a terminal width of 80 columns (argparse reads `COLUMNS`, falling back to 80 when stdout is
not a TTY; other widths re-flow the text) and under CPython 3.13, where argparse prints the
heading `options:` (`optional arguments:` before 3.10), `html2text --help` prints exactly:

```text
usage: html2text [-h] [--default-image-alt DEFAULT_IMAGE_ALT] [--pad-tables]
                 [--no-wrap-links] [--wrap-list-items] [--wrap-tables]
                 [--ignore-emphasis] [--reference-links] [--ignore-links]
                 [--ignore-mailto-links] [--protect-links] [--ignore-images]
                 [--images-as-html] [--images-to-alt] [--images-with-size]
                 [-g] [-d] [-e] [-b BODY_WIDTH] [-i LIST_INDENT] [-s]
                 [--escape-all] [--bypass-tables] [--ignore-tables]
                 [--single-line-break] [--unicode-snob] [--no-automatic-links]
                 [--no-skip-internal-links] [--links-after-para] [--mark-code]
                 [--backquote-code-style] [--decode-errors DECODE_ERRORS]
                 [--open-quote OPEN_QUOTE] [--close-quote CLOSE_QUOTE]
                 [--version] [--include-sup-sub]
                 [filename] [encoding]

positional arguments:
  filename
  encoding

options:
  -h, --help            show this help message and exit
  --default-image-alt DEFAULT_IMAGE_ALT
                        The default alt string for images with missing ones
  --pad-tables          pad the cells to equal column width in tables
  --no-wrap-links       don't wrap links during conversion
  --wrap-list-items     wrap list items during conversion
  --wrap-tables         wrap tables
  --ignore-emphasis     don't include any formatting for emphasis
  --reference-links     use reference style links instead of inline links
  --ignore-links        don't include any formatting for links
  --ignore-mailto-links
                        don't include mailto: links
  --protect-links       protect links from line breaks surrounding them with
                        angle brackets
  --ignore-images       don't include any formatting for images
  --images-as-html      Always write image tags as raw html; preserves
                        `height`, `width` and `alt` if possible.
  --images-to-alt       Discard image data, only keep alt text
  --images-with-size    Write image tags with height and width attrs as raw
                        html to retain dimensions
  -g, --google-doc      convert an html-exported Google Document
  -d, --dash-unordered-list
                        use a dash rather than a star for unordered list items
  -e, --asterisk-emphasis
                        use an asterisk rather than an underscore for
                        emphasized text
  -b, --body-width BODY_WIDTH
                        number of characters per output line, 0 for no wrap
  -i, --google-list-indent LIST_INDENT
                        number of pixels Google indents nested lists
  -s, --hide-strikethrough
                        hide strike-through text. only relevant when -g is
                        specified as well
  --escape-all          Escape all special characters. Output is less
                        readable, but avoids corner case formatting issues.
  --bypass-tables       Format tables in HTML rather than Markdown syntax.
  --ignore-tables       Ignore table-related tags (table, th, td, tr) while
                        keeping rows.
  --single-line-break   Use a single line break after a block element rather
                        than two line breaks. NOTE: Requires --body-width=0
  --unicode-snob        Use unicode throughout document
  --no-automatic-links  Do not use automatic links wherever applicable
  --no-skip-internal-links
                        Do not skip internal links
  --links-after-para    Put links after each paragraph instead of document
  --mark-code           Mark program code blocks with [code]...[/code]
  --backquote-code-style
                        Multi line code block using tri-backquote style
  --decode-errors DECODE_ERRORS
                        What to do in case of decode errors.'ignore', 'strict'
                        and 'replace' are acceptable values
  --open-quote OPEN_QUOTE
                        The character used to open quotes
  --close-quote CLOSE_QUOTE
                        The character used to close quotes
  --version             show program's version number and exit
  --include-sup-sub     Include the sup and sub tags
```

Note the help strings exactly as shown, including the missing space in
`What to do in case of decode errors.'ignore', 'strict'`.
