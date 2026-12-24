# Compatibility with html2text 2025.4.15

This table lists every public name, setting, command-line flag and module of html2text
2025.4.15 and says whether scribal matches it. **same** means the same name, signature,
default and output. Where the output is concerned, that is checked by the golden corpus, the
differential tests and html2text's own test suite (see [04-proof](design/04-proof.md)).
**differs** means a documented difference.

To migrate, change the import:

```python
import scribal as html2text
```

The command is `scribal` instead of `html2text`. It takes the same flags and gives the same
output.

## Summary

| Area | Rows | same | differs | Detail |
|---|---:|---:|---:|---|
| Modules | 9 | 7 | 2 | [compat/modules.md](compat/modules.md) |
| Module-level names | 39 | 34 | 3 (and 2 added) | [compat/modules.md](compat/modules.md) |
| `HTML2Text` methods and attributes | 33 | 28 | 5 | [compat/api.md](compat/api.md) |
| Settings | 35 | 35 | 0 | [compat/settings.md](compat/settings.md) |
| `config` constants | 45 | 31 | 14 | [compat/config-utils.md](compat/config-utils.md) |
| `utils` and `elements` names | 18 | 18 | 0 | [compat/config-utils.md](compat/config-utils.md) |
| Command-line flags and arguments | 39 | 38 | 1 | [compat/cli.md](compat/cli.md) |

## The differences

- **Version attributes.** `scribal.__version__` and `scribal._version.version` give
  scribal's own version (`(0, 1, 0)` and `"0.1.0"`). html2text gives `(2025, 4, 15)`.
  `scribal._version.compat_version` is `"2025.4.15"`, and `scribal --version` prints that.
- **Distribution and command name.** The wheel is `scribal`. It installs the module
  `scribal` and the command `scribal`. It does not ship a top-level `html2text` module, so
  nothing shadows an installed html2text. argparse names the program after the command, so
  usage and error lines say `scribal`.
- **Converter state.** html2text keeps about 45 parser and renderer attributes in
  `vars(HTML2Text())`, and their contents are not part of its contract. In scribal that
  state lives in the Rust core. Five read-only properties expose the parts that tests read:
  `abbr_title`, `abbr_data`, `abbr_list`, `acount` and `outcount`. Writing to them raises
  `AttributeError`. The other attributes are absent.
- **Regular-expression comments.** Four `config` patterns are VERBOSE:
  `RE_MD_BACKSLASH_MATCHER`, `RE_MD_DASH_MATCHER`, `RE_MD_DOT_MATCHER` and
  `RE_MD_PLUS_MATCHER`. They have the same flags and match the same text, but the comments
  inside the pattern strings are scribal's own, so `==` on the compiled patterns is false.
- **Changing `config` at run time.** In both libraries, changing a `config` constant that
  is a setting default changes the default of instances created afterwards, and changing
  `config.UNIFIABLE` changes how named entities are written. html2text also reads its
  regular expressions, `BOLD_TEXT_STYLE_VALUES` and `TABLE_MARKER_FOR_PAD` while it
  converts. scribal's Rust core has its own copies of those 14 constants, so changing them
  has no effect on scribal's output.
- **Internal helpers.** `handle_emphasis` and `previousIndex` are rendering helpers called
  only from inside html2text. scribal does that work in Rust and does not expose them.

## The interpreter's html.parser

html2text tokenizes with the standard library's `html.parser`, and CPython has changed that
module in patch releases: in 3.13.4, 3.13.6, 3.13.8, 3.13.10 and 3.13.15, with backports to
3.9, 3.10, 3.11 and 3.12. So html2text's output for the same input depends on the interpreter.
On 3.13.11, for example, 731 of 4,000 random documents convert differently than on 3.13.3.
scribal carries a port of each distinct revision. It chooses one from `sys.version_info`
using one table, `scribal._parser.TABLE`, so that it gives what html2text gives on the
interpreter it runs on. `scribal._parser_revision` names the revision in use.

| CPython releases | Revision | What it changed |
|---|---|---|
| 3.9.0–3.9.1 | 3.9.0 | an attribute value may be followed by commas |
| 3.9.2–3.9.23 | 3.9.2 | `_markupbase` raises `NotImplementedError` (3.9 only) |
| 3.10.0–3.10.18, 3.11.0–3.11.13, 3.12.0–3.12.11, 3.13.0–3.13.3 | 3.10.0 | `_markupbase` raises `AssertionError` |
| 3.9.24, 3.10.19, 3.11.14, 3.12.12 | 3.10.19 | WHATWG scanning of comments, tags and attributes; `title` and `textarea` hold text with references; markup left open at the end of input is dropped; CDATA sections run to `]]>` |
| 3.9.25, 3.10.20, 3.11.15, 3.12.13 | 3.10.20 | `xmp`, `iframe`, `noembed`, `noframes` and `plaintext` hold raw text |
| 3.10.21–3.10.22, 3.11.16–3.11.18, 3.12.14–3.12.16 | 3.10.21 | `feed()` holds back input until it outgrows what the last pass could not use |
| 3.13.4–3.13.5 | 3.13.4 | a named reference in an attribute value is replaced only when it is an exact `html5` name; only `<![CDATA[` opens a marked section |
| 3.13.6–3.13.7 | 3.13.6 | the WHATWG scanning of 3.10.19 |
| 3.13.8–3.13.9, 3.14.0 | 3.13.8 | CDATA sections run to `]]>` |
| 3.13.10–3.13.14, 3.14.1–3.14.6 | 3.13.10 | the raw-text elements of 3.10.20; an unterminated reference at the end of input is reported as one (`&#12abc` raises `ValueError`, as in html2text) |
| 3.13.15–3.13.18, 3.14.7–3.14.11, 3.15.0–3.15.3 | 3.13.15 | `<!-->` closes a comment before a later `-->` is searched for; the held-back `feed()` of 3.10.21 |

Each revision is named after the first CPython tag that shipped it. The releases listed are
every tag up to 3.9.25, 3.10.22, 3.11.18, 3.12.16, 3.13.18, 3.14.11 and 3.15.3, compared file
by file. Where the choice is uncertain, scribal says so:

| Case | What scribal does | Status |
|---|---|---|
| A release newer than the table (3.13.19, 3.16) | uses the last revision listed for its line, or the newest revision for a new line; `scribal._parser_revision_checked` is `False`. CI fails on such an interpreter until the table is checked against it | may differ |
| A pre-release (alpha, beta, release candidate) | as above, `_parser_revision_checked` is `False` | may differ |
| A distribution's CPython with backported `html.parser` fixes (Debian, Ubuntu, RHEL patch security fixes into older version numbers) | chooses by the version number, which may not be the parser that interpreter ships | may differ |
| CPython 3.9.0 and 3.9.1 | no build of these interpreters exists to test on; the revision was compared with html2text on 3.9.2 running 3.9.1's `html/parser.py` and `_markupbase.py` | checked indirectly |

The golden corpus (`docs/spec/golden.jsonl`) was recorded on CPython 3.13.3. Its library cases
are replayed with that interpreter's revision on whichever interpreter runs the tests.

The `repr()` inside an error message, and `int()` of non-ASCII digits in `charref()`, use the
Unicode 15.1 tables of CPython 3.13. Other interpreter lines have other Unicode versions, so a
character assigned after Unicode 15.1, or one assigned before it but not yet known to 3.9 to
3.12, can appear differently in such a message.

## Integers in the input

html2text reads integers from the input with Python's `int()`: an `<ol start>`, a decimal or
hexadecimal character reference, and a google_doc `margin-left`. A Python `int` has no size
limit, so scribal keeps list numbers and nesting depths as decimal digits, not 64-bit integers.
`<ol start=9223372036854775807>` counts on to `9223372036854775808.` as html2text does.

Since CPython 3.11, 3.10.7 and 3.9.14, `int()` refuses a decimal string longer than
`sys.get_int_max_str_digits()` (4,300 by default), and `str()` refuses to write one. scribal
reads the current limit at each call, so `sys.set_int_max_str_digits()`, `-X int_max_str_digits`
and `PYTHONINTMAXSTRDIGITS` all apply. A `start` over the limit counts from 1. A character
reference over it, or a list number that grows past it, raises the interpreter's `ValueError`.
That error has three wordings: 3.9.14 and 3.10.7; 3.9.15, 3.10.8 and 3.11.0–3.11.1; and 3.11.2
and later. `scribal._settings.limit_wording` chooses one by version, from the same tags.

A google_doc nesting depth too large to repeat raises `OverflowError` or `MemoryError`, as
html2text does; a depth that fits is written out however long it is, as it is there.

| Case | What scribal does | Status |
|---|---|---|
| CPython 3.15 and a depth below -2⁶³ or above 2⁶³ | `OverflowError: cannot fit 'int' into an index-sized integer`. Once a call site is warm, CPython 3.15 takes a specialised path that says `Python int too large to convert to C ssize_t`, so html2text's message depends on what ran before it in the process | may differ (message only) |
| A distribution that backported the limit to an earlier patch release | that line's first wording | may differ (message only) |

## Behaviour not matched

No output difference is known on any interpreter in the table above (see
[04-proof](design/04-proof.md)). The last one fuzzing found was fixed:
`<blockquote>x<ul><pre></pre><blockquote>`, an empty `<pre>` in a list in a block quote.
`crates/scribal-core/tests/pre_in_quoted_list.rs` keeps that family as regression cases.
