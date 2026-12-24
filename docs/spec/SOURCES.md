# Sources and provenance

This spec describes **html2text 2025.4.15** (PyPI, GPL-3.0-or-later, by Aaron Swartz and
contributors, maintained by Alireza Savand). It was written for a clean-room
reimplementation (scribal, MIT OR Apache-2.0). The spec author read no implementation or test
source of html2text. The spec contains no code from html2text or anywhere else. API names,
option names, CLI flags, defaults, help text and exact output strings are reproduced as
interface. Everything else is described in the spec author's own words, from observation.

## Documents read

| Source | Version / URL | Used for |
|---|---|---|
| PyPI project page and installed metadata | https://pypi.org/project/html2text/2025.4.15/ | version, licence, Python requirement, entry points |
| README.md | https://github.com/Alir3z4/html2text/blob/2025.4.15/README.md | purpose, usage, option list |
| ChangeLog.rst | https://github.com/Alir3z4/html2text/blob/2025.4.15/ChangeLog.rst | history, performance and leak entries |
| AUTHORS.rst | same tag | attribution |
| docs/usage.md, docs/how_it_works.md, docs/test.md, docs/contributing.md, docs/about.md, docs/index.md | same tag, `docs/` | option descriptions (two errors noted in `02-cli.md`), test runner (`tox`) |
| pyproject.toml | same tag | metadata fields only (name, licence, `requires-python`, scripts entry point) |
| Repository file listing | GitHub tree API for the tag | module and test file *names* only |
| Python 3.13 docs: `html.parser`, `textwrap`, `html.entities`, `urllib.parse.urljoin`, `re` (`\s`), `argparse` | https://docs.python.org/3.13/library/ | tokeniser, wrapping, entity tables, URL joining semantics |

Permitted but not separately consulted: the WHATWG HTML standard
(https://html.spec.whatwg.org/), CommonMark (https://spec.commonmark.org/) and GitHub issue/PR
discussions (https://github.com/Alir3z4/html2text/issues). Behaviour such as the `<pre>`
leading-newline rule was established by black-box runs alone.

Not read: any `html2text/*.py`, anything in `test/` (scripts or `.html`/`.md` fixtures), the
sdist, the wheel, installed site-packages files, `inspect.getsource` output, `tox.ini`,
`.github/` workflows, and blog posts quoting the code.

## Black-box environment

- CPython **3.13.3** (Homebrew build, macOS, Apple M3 Max), isolated venv.
- `pip install html2text==2025.4.15` and `pytest==9.2.0`.
- Interface introspection: `dir()`, `inspect.signature()`, `help()`, `type()`/`repr()` of
  public values (constants, regexes' `.pattern` and `.flags`), and `html2text --help` /
  `--version`.
- Behaviour: probe scripts called `HTML2Text(...)` with chosen settings and `handle()`,
  `feed()`/`finish()`, `optwrap()` and the public `utils` functions on inputs written by the
  spec author. They also ran the CLI as a subprocess. Every example in the spec was generated
  by `build.py`, which runs the package on the listed inputs.
- Upstream test suite: fetched from the tag tarball and run with pytest **without opening
  any of its files**. Only pytest's own collection and summary output, a subprocess-argv
  logger and a module-attribute access tracer were observed (`test-suite.md`).
- No Docker. At most 4 parallel processes.

**Incidental exposure, disclosed.** Before the harness caught exceptions, a few uncaught
Python tracebacks were printed during probing: an `IndexError` from `pad_tables` with a
nested table, an `AssertionError` from `utils.list_numbering_start`, and
`UnicodeDecodeError`s from the CLI. A standard traceback shows the source line where each
frame was executing, so a handful of html2text source lines appeared in the terminal
output. The spec uses only the exception type and message from these runs, which are
observable interface. The harness was then changed to print only `type: message`, and CLI
stderr is recorded as its last line only.

## Recorded data

**`golden.jsonl`**: 3 731 lines, one JSON object each:
`{"html": str, "options": {setting: value}, "baseurl": str, "bodywidth": int|null,
"out": str|null, "tag": str, ["error": str]}`.
To reproduce a case: `h = HTML2Text(baseurl=baseurl)` when `bodywidth` is `null`
(the constructor default, 78), otherwise `HTML2Text(baseurl=baseurl, bodywidth=bodywidth)`.
Then `setattr(h, k, v)` for each option, in the order listed, and compare `h.handle(html)`
with `out` byte for byte. `tag` names the probe group (e.g. `link`, `table`, `gdoc`, `wrap`,
`em-before-char`, `block-raw`). Groups ending in `-raw` use `bodywidth` 0. One case has
`"out": null, "error": "IndexError"`: `handle()` must raise that exception type.
`bodywidth` 0 means no wrapping (raw output).

**`cli.jsonl`**: 70 lines: `{"args": [str], "stdin": str, "files_base64": {name: b64},
"stdout": str, "exit": int, "stderr_last_line": str}`. Write each file in `files_base64`
into an empty working directory, run `html2text ARGS` there with `stdin` on standard input
(UTF-8), and compare stdout and the exit status exactly. For failures, compare the last
stderr line (see `02-cli.md`).

**Wikipedia pages** used only for throughput measurement (`performance-claims.md`). Their
URLs are recorded there. The pages are not committed.

## Licence note for the implementer

The spec and both JSONL files are original work of the spec author: prose, plus outputs
recorded from inputs it wrote. They may be committed to scribal under MIT OR Apache-2.0.
The upstream test suite (GPL-3.0-or-later) may only be fetched and run, never committed.
