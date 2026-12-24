# 00 — Overview of the target: html2text 2025.4.15

This spec was written on the "dirty side" of a clean-room reimplementation. It describes the
observable behaviour of the PyPI package **html2text 2025.4.15** (GPL-3.0-or-later). It was
built from that package's prose documentation, its metadata and runtime interface (`dir()`,
`inspect.signature`), and black-box runs of the installed package. No implementation or test
source of html2text was read (see `SOURCES.md`). Everything here is described in our own words.

Examples in these files use this notation:

```text
"<html input>"  [setting=value; bodywidth=N; baseurl="..."]
    -> "exact output string, JSON-escaped"
```

An example with no bracket used `HTML2Text()` defaults, which equal the module function
`html2text.html2text(html)`. All examples and `golden.jsonl` were produced by a script that
called the installed package. None were written by hand.

## Purpose

html2text turns a page of HTML into plain text that is also valid Markdown: headings become
`#` lines, emphasis becomes `_x_`/`**x**`, links become `[text](url)` or reference links,
lists become `  * item`, tables become pipe tables, and so on. Paragraphs are re-wrapped to a
line width (78 by default).

## Package facts (from metadata)

| Field | Value |
|---|---|
| Name / version | `html2text` / `2025.4.15` |
| Summary | `Turn HTML into equivalent Markdown-structured text.` |
| Licence | `GPL-3.0-or-later` (the replacement is MIT OR Apache-2.0, a separate work) |
| Requires-Python | `>=3.9`. Classifiers list 3.9 to 3.13, CPython and PyPy |
| Runtime dependencies | none (standard library only) |
| Typed | ships a `py.typed` marker (PEP 561) |
| Console script | `html2text = html2text.cli:main` |
| Version attributes | `html2text.__version__ == (2025, 4, 15)` (a **tuple**, not a string); `html2text.__version_tuple__ == (2025, 4, 15)`; `html2text._version.version == "2025.4.15"`, `html2text._version.__version__ == "2025.4.15"`, `html2text._version.version_tuple == (2025, 4, 15)`, `VERSION_TUPLE` and `TYPE_CHECKING` also exist there |

## Modules a drop-in replacement must provide

| Module | Contents (public names) |
|---|---|
| `html2text` | `html2text()`, `HTML2Text`, `config`, `utils`, `elements`, and the names listed in `01-api.md` |
| `html2text.config` | constants: see `01-api.md` §Config |
| `html2text.utils` | helper functions: see `01b-utils.md` |
| `html2text.elements` | `AnchorElement`, `ListElement` (slot classes, see `01-api.md`) |
| `html2text.cli` | `main()` (no arguments, returns `None`) |
| `html2text.__main__` | runs `cli.main()`, so `python -m html2text` works |
| `html2text._typing` | `OutCallback`, a Protocol whose `__call__(self, s: str) -> None` |
| `html2text._version` | see the table above |

## Entry points

1. **Function**: `html2text.html2text(html: str, baseurl: str = '', bodywidth: Optional[int] = None) -> str`.
   It is the same as `HTML2Text(baseurl=baseurl, bodywidth=W).handle(html)`, where `W` is
   `bodywidth`, or `config.BODY_WIDTH` (78) when `bodywidth` is `None`.
2. **Class**: `html2text.HTML2Text(out=None, baseurl='', bodywidth=78)`. Set settings as
   attributes, then call `.handle(html)`. See `01-api.md`.
3. **CLI**: the `html2text` console script and `python -m html2text`. Both run
   `html2text.cli:main`. They differ only in the program name argparse prints in usage
   lines: `html2text` for the script, `__main__.py` for `-m`. See `02-cli.md`.

## Encoding handling

- The library works on `str` only. Passing `bytes` to `html2text()`/`handle()` raises
  `TypeError` (message on CPython 3.13: `a bytes-like object is required, not 'str'`).
  Passing `None` raises `AttributeError` (`'NoneType' object has no attribute 'replace'`).
- No charset sniffing: a `<meta charset>` element is ignored. A leading U+FEFF (BOM) in the
  string is kept as an ordinary character.
- Output is `str`. Non-ASCII text passes through unchanged. The exception is a small set of
  named entities and character references, which become ASCII unless `unicode_snob` is set
  (`05-text.md`).
- The CLI reads raw bytes (a file, or stdin when no filename or `-` is given), decodes them
  with the positional `encoding` argument (default `utf-8`) and `--decode-errors` (default
  `strict`), and writes the result to stdout as UTF-8. See `02-cli.md`.

## Processing model (as observed)

Black-box runs show three separable stages, and the public methods expose each one:

1. **Tokenising.** `HTML2Text` *is* a subclass of the standard library's
   `html.parser.HTMLParser` (`issubclass(HTML2Text, html.parser.HTMLParser)` is `True`; MRO
   `HTML2Text → HTMLParser → _markupbase.ParserBase → object`). It uses
   `convert_charrefs=False`, so entity and character references arrive as separate events.
   Tag names and attribute names are lower-cased, as in `HTMLParser`.
   `HTML2Text.CDATA_CONTENT_ELEMENTS == ("script", "style")`. All tokenising edge cases
   (a bare `<`, unknown entities, unterminated comments, `</ b>`, ...) follow
   `html.parser` as found in **CPython 3.13.3**, where the golden data was recorded.
   *Caution:* later CPython patch releases (3.13.4+ and 3.14) changed `html.parser` for
   comments, unterminated constructs and script/style content. The `malformed` cases in
   `golden.jsonl` pin the 3.13.3 behaviour. A Rust port should copy the 3.13.3 tokeniser.
2. **Rendering to raw text.** Events are rendered to unwrapped Markdown. `finish()` returns
   this raw text (`01-api.md`). It equals the `handle()` output when `body_width` is `0`
   and `pad_tables` is off.
3. **Wrapping.** `optwrap(raw)` re-wraps lines to `body_width` and normalises blank lines
   (`05-text.md` §Wrapping). It returns the text unchanged when `body_width` is `0` or
   `None`.
4. **Table padding.** Only when `pad_tables` is true: `utils.pad_tables_in_text()` runs on
   the wrapped text (`03b-tables.md`).

`handle(html)` returns stage 4 applied to stage 3 applied to stage 2. This was checked
black-box: for each tested input, `h.handle(x) == h.optwrap(finish-after-feed(x))` when
`pad_tables` is off.

## Spec file map

| File | Topic |
|---|---|
| `01-api.md`, `01b-utils.md` | Python API, every setting, config constants, utils functions |
| `02-cli.md` | CLI flags, help text, exit codes |
| `03-blocks.md`, `03b-tables.md` | Block elements, blank lines, lists, code, tables |
| `04-inline.md`, `04b-links.md` | Emphasis, code, quotes, abbr, sup/sub; links and images |
| `05-text.md`, `05b-escaping.md` | Whitespace, wrapping, entities; Markdown escaping, google_doc, malformed HTML |
| `06-edge-cases.md` | Oddities, exceptions, empty and huge input |
| `performance-claims.md` | Speed claims and measured throughput |
| `test-suite.md` | Running html2text's own tests against a replacement |
| `golden.jsonl`, `cli.jsonl` | Recorded input→output cases |
| `SOURCES.md` | Provenance |
