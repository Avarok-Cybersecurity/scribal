# Upstream test suite: how to run it against scribal

The spec author never opened the upstream test files or fixtures. Everything below comes from
the repository file listing, pytest's collection output, and runtime tracing of which
interface names and subprocess commands the suite uses.

## Getting it

- Source: the `test/` directory of the tag `2025.4.15` of `https://github.com/Alir3z4/html2text`,
  for example from `https://codeload.github.com/Alir3z4/html2text/tar.gz/refs/tags/2025.4.15`
  (extract only `html2text-2025.4.15/test/`).
- Contents: 153 files: `__init__.py`, `test_html2text.py`, `test_memleak.py`,
  `test_newlines_on_multiple_calls.py`, 74 `*.html` fixtures and 75 `*.md` expected outputs.
- Licence: GPL-3.0-or-later. Run it in CI from a fetched copy. **Do not vendor it into the
  scribal repository.** The implementer must not read it either, only run it. Treat it as
  a black-box oracle.
- Upstream docs say to run tests with `tox` (docs/test.md). pytest alone is enough.

## Baseline result

Run from the directory that *contains* `test/`, with the original package installed
(CPython 3.13.3, pytest 9.2.0):

```text
python -m pytest -q -p no:cacheprovider test
196 passed, 3 warnings
```

The 3 warnings are pytest deprecation warnings (generator passed to `parametrize`), not
failures. The 196 tests, by collected test function (the purposes are inferred from names
and traces only):

| File | Test function | Count |
|---|---|---|
| `test_html2text.py` | `test_module` (parametrised; 74 = the number of `.html` fixtures) | 74 |
| `test_html2text.py` | `test_command` (parametrised; the traced CLI subprocess count is also 73) | 73 |
| `test_html2text.py` | `test_function` (parametrised) | 43 |
| `test_html2text.py` | `test_strong_emptied` | 1 |
| `test_html2text.py` | `test_tag_callback` | 1 |
| `test_memleak.py` | `test_abbr_data`, `test_empty_string`, `test_same_string` | 3 |
| `test_newlines_on_multiple_calls.py` | `test_newline_on_multiple_calls` | 1 |

## What the replacement must provide

The suite imports the package **as `html2text`**, so scribal's Python package must install
a module of that name in the test venv, or be aliased to it. Runtime tracing showed:

- Module-level names used directly by the tests: `html2text.HTML2Text` and
  `html2text.html2text`.
- Modules loaded during the run: `html2text`, `html2text.config`, `html2text.utils`,
  `html2text.elements`, `html2text._typing`, `html2text._version`. The tests reach only the
  first one directly. The others were imported by the original package itself. A
  replacement needs whatever its own `__init__` imports, but should provide `config` and
  `utils` for API parity (`01-api.md`, `01b-utils.md`).
- Attributes set on `HTML2Text` instances by the tests: `backquote_code_style`, `baseurl`,
  `body_width`, `bypass_tables`, `default_image_alt`, `emphasis_mark`, `escape_snob`,
  `google_doc`, `hide_strikethrough`, `ignore_mailto_links`, `ignore_tables`,
  `images_as_html`, `images_to_alt`, `images_with_size`, `include_sup_sub`, `inline_links`,
  `mark_code`, `pad_tables`, `protect_links`, `single_line_break`, `strong_mark`,
  `tag_callback`, `ul_item_mark`, `unicode_snob`, `wrap_links`, `wrap_list_items`,
  `wrap_tables`, and also an arbitrary attribute `fn`. So instances must accept assignment
  of new, unknown attributes (a plain Python object, not `__slots__`).
- **CLI**: `test_command` runs `sys.executable -m html2text [FLAGS] FILE` as a subprocess 73
  times, so `python -m html2text` must work in that interpreter and print to stdout. Flags
  seen: `--backquote-code-style`, `--body-width=0`, `--bypass-tables`,
  `--default-image-alt=Image`, `--escape-all`, `--ignore-mailto-links`, `--ignore-tables`,
  `--images-as-html`, `--images-to-alt`, `--images-with-size`, `--include-sup-sub`,
  `--mark-code`, `--no-wrap-links`, `--pad-tables`, `--protect-links`, `--reference-links`,
  `--single-line-break`, `--unicode-snob`, `--wrap-list-items`, `--wrap-tables`, `-b`, `-d`,
  `-e`, `-g`, `-s`. The `--body-width=N` form with `=` must parse (argparse semantics).

## Recipe for scribal CI

1. Create a fresh venv. Install the scribal wheel built by maturin (it must provide the
   import name `html2text` and `python -m html2text`). Install pytest. Do **not** install
   the original html2text.
2. Check that `python -c "import html2text, sys; print(html2text.__file__)"` points at
   scribal.
3. Download and extract the `test/` directory as above into a scratch directory outside
   the repository.
4. From that scratch directory: `python -m pytest -q -p no:cacheprovider test`.
5. Pass criterion: `196 passed`. Any failure is a behaviour difference: compare it
   against `golden.jsonl` / `cli.jsonl` and fix scribal, never the test.

If scribal ships under its own import name (e.g. `scribal`), add a small shim package named
`html2text` in the test venv only, which re-exports scribal's API. The shim must provide
`__main__` for `-m`, and expose `config` and `utils`. Keep the shim in the CI workflow,
not in the published wheel, unless drop-in replacement is a product goal.

## Relation to the spec's own cases

`golden.jsonl` (3 731 cases) and `cli.jsonl` (70 cases) were produced by this spec's own
probes, not derived from the upstream fixtures. They can be committed under scribal's
licence because they are outputs of black-box runs on inputs the spec author wrote. Run
them as scribal's primary conformance tests. The upstream suite is a second, independent
check.
