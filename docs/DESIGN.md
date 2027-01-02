# scribal — design

scribal is an independent implementation of the `html2text` 2025.4.15 interface (the module
function, the `HTML2Text` class and its settings, the `config`, `utils` and `elements`
modules, and the CLI) with the same output, written from the behavioural specification in
[`docs/spec/`](spec/00-overview.md) (clean room; see `NOTICE`). Chapters:

| Chapter | Content |
|---|---|
| [01-interface](design/01-interface.md) | the API being matched; the compatibility table is [COMPAT.md](COMPAT.md) |
| [02-architecture](design/02-architecture.md) | crates, the Python layer, the pure core, the I/O boundary |
| [03-speed](design/03-speed.md) | the speed thesis, the mechanism and the predicted numbers |
| [04-proof](design/04-proof.md) | golden corpus, upstream suite, differential and property tests, negative controls |
| [05-bench](design/05-bench.md) | benchmark method |

## In one paragraph

html2text spends its time in Python: half in the standard library's `html.parser` tokenizer,
half in its own per-token handlers and string building. scribal does both in Rust. The
tokenizer is a port of CPython 3.13.3's `html/parser.py` and `_markupbase.py` (PSF-2.0,
permissive), whose exact leniency the output depends on; the writer reproduces html2text's
observable output rules from the spec. Python sees one call per document: settings are read
from the `HTML2Text` instance once, the HTML string crosses into Rust once, and one `str`
comes back. The GIL is released during conversion, so threads convert documents in parallel.
`tag_callback`, the one per-tag Python hook, is honoured by calling back into Python only when
it is set.

## Laws

- SBIO: tokenizer and writer are pure functions over `&str`; the CLI's file, stdin and stdout
  handling and the Python boundary are the only I/O.
- SSOT: settings, their defaults and the CLI flags live in one table that generates the Python
  `config` constants, the `HTML2Text` attribute defaults and the CLI parser.
- PCND: defaults are exactly the interface's documented defaults, held in that one table.
- Files ≤ 250 lines (`scripts/guards.sh`); no test-only code in shipped code; no `unsafe`.

## Fuzzing

`fuzz/` has three targets, each run for two minutes on every pull request and push and for half an hour every week
(`.github/workflows/fuzz.yml`), with overflow checks:

- `document`: any HTML, any settings, any `html.parser` revision. Converting in one call equals feeding, finishing and
  wrapping step by step, and a `tag_callback` that declines every tag changes nothing.
- `helpers`: the functions behind `scribal.utils`. Wrapping loses no character and keeps the width, padding keeps every
  cell, escaping only adds backslashes, and list numbers equal `i128` arithmetic.
- `repeated`: a short fragment repeated to 256 KiB, which must finish far below the limit of 10 seconds.

Not covered by a target: the Python binding itself (`tests/` calls it), and the equality with html2text, which the
differential tests check in Python.

Time is not in proportion to the input in two cases, both inherited. Quotes and lists nested *n* deep write *n* marks on
every line, as html2text does, so the output itself grows with the square of the depth. And on a Python whose own
`html.parser` searches the rest of the text again at every tag nobody closed (before the change CPython made in 2025),
scribal reproduces that parser and its cost. Limit the size of a document you do not trust.
