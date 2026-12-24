# 02 — Architecture

This chapter covers scribal's three layers. A pure Rust core does all the conversion. A PyO3
extension module carries values across the boundary between Python and Rust. A thin Python
package presents html2text's names.

## Layers

| Layer | Where | Does |
|---|---|---|
| Python package | `python/scribal/` | html2text's modules and names; reads settings off the instance; the CLI's file and stdin I/O |
| Extension module | `crates/scribal-py` (PyO3 0.30, abi3, CPython 3.9+) | converts Python values to Rust and back; releases the GIL; bridges `tag_callback` |
| Core | `crates/scribal-core` | tokenizer, writer, wrapping, escaping, tables, URL joining. No I/O, no PyO3, `#![forbid(unsafe_code)]` |

The core is pure. It takes `&str` and settings and returns `String`. Files, stdin, stdout and
Python objects stay in the outer layers (SBIO), so the Rust tests drive the core directly,
with no mocks.

## The core

- **Tokenizer** (`tokenizer/`): a port of CPython's `html/parser.py` and `_markupbase.py`
  with `convert_charrefs=False`. CPython changed the module in patch releases, and html2text's
  output follows whichever one runs it, so the port covers every distinct revision from 3.9.0
  to 3.15 in one implementation. `Revision` (`revision.rs`) names each one and lists its
  `Features`: WHATWG tag and comment scanning, how `<![` opens, raw-text elements, references
  at the end of input, the held-back `feed`. The scanning code branches on those flags; the
  tag patterns that differ only in their whitespace class share one implementation through
  `Lexis` (`scan.rs`). The tokenizer works over byte offsets in the input `&str` and uses
  `memchr` to find `<` and `&`. Like the original, it handles partial input at `feed` and
  flushes it at `close`. It calls a `Sink` for each start tag, end tag, data, character
  reference and entity reference, so no token objects are allocated.
- **Writer** (`writer/`): html2text's rendering behaviour as one state machine over the
  `Sink` events. Its parts are blocks and breaks (`emit.rs`), inline marks (`inline.rs`),
  lists (`lists.rs`), `<pre>` (`pre.rs`), links and images (`links.rs`), tables
  (`tables.rs`) and Google Docs styles (`gdoc.rs`). Output collects in one `String`. In
  piece mode it also records where each `out()` call ended, so an `out` callback receives
  the same pieces html2text sends. Reference links are indexed in a hash map, so deduplicating
  them costs constant time per link and 20,000 links stay linear.
- **Text passes** (`text/`): the wrapping pass, a port of CPython's `textwrap` behaviour used
  by html2text's wrapping; Markdown escaping; table padding; entity tables (generated from
  `html/entities.py` by `scripts/gen-tables.py`); `str.isspace`, `isalnum`, `isdecimal` and
  `isprintable` ranges for Unicode 15.1; `int()` of a string, with the interpreter's digit
  limit, and an unbounded decimal integer for list numbers (`pyint.rs`, `intlimit.rs`,
  `bigdec.rs`); and
  `urljoin`, a port of `urllib.parse`.

## The extension module

`Core` wraps one `Converter` per `HTML2Text` instance. Every method takes the settings tuple,
converts it into a `Settings` struct (fails fast on a missing value or a wrong type), and runs
the core inside `py.detach`, which releases the GIL. The last element of the tuple is
`config.UNIFIABLE` if the caller has changed it, and `None` otherwise, because html2text
looks named entities up in that table on every call. Several Python threads can therefore
convert at once on several cores (see 05-bench).

When a `tag_callback` is set, the core calls the `TagHook` trait for each tag. The bridge
takes the GIL back for that call and builds the `attrs` dict. It collects the callback's `o`,
`p`, `pbr` and `soft_br` calls into a list on the instance and returns them to the writer in
order. A Python exception raised in the callback goes back to the caller unchanged.

## The Python package

`HTML2Text` subclasses `html.parser.HTMLParser` for its type and inherited methods.
`handle()` is a single call into Rust: tokenize, write, wrap and pad. `_parser` maps
`sys.version_info` to the tokenizer revision with one table. Each `HTML2Text` passes that
revision to its `Core`, and import fails if the table names a revision the extension lacks. `feed`, `close` and
`finish` map one-to-one onto core methods. `utils` functions call core helpers. `config`
holds html2text's constants. `cli` builds the argparse parser from the option table in
`_cli_options.py`, so the help text and its order match html2text's.

## Build

A Cargo workspace with the two crates, built by maturin in mixed layout. The extension module
is `scribal._scribal`. Release builds use fat LTO and one codegen unit. The wheel is abi3, so
one wheel per platform serves CPython 3.9 to 3.13 and later.
