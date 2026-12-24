# 04 — Proof

This chapter lists the evidence that scribal's output is html2text's output, and the controls
that show each check can fail. Five independent sources cover different ground: the golden
corpus, html2text's own test suite, differential tests against html2text itself, Rust unit and
property tests, and the benchmark's equality check.

## The checks

| Check | Where | What it covers | Result |
|---|---|---|---|
| Golden corpus (Rust) | `crates/scribal-core/tests/golden.rs` | all 3,731 lines of `docs/spec/golden.jsonl` through the core, with settings, widths, base URLs and the one expected error | 3,731 of 3,731 |
| Golden corpus (Python) | `tests/test_golden.py` | the same 3,731 lines through the installed package, and the 70 lines of `docs/spec/cli.jsonl` through the `scribal` command (stdout, stderr, exit status) | 3,731 of 3,731; 70 of 70 |
| html2text's test suite | `compat/run-upstream-suite.sh`, `.github/workflows/upstream-suite.yml` | html2text 2025.4.15's own tests, unmodified, through a throwaway `html2text` shim over scribal. The suite is downloaded at the tag, checked against a pinned SHA-256 and deleted afterwards. It is never committed, and nobody working on scribal reads it | `196 passed, 3 warnings` (html2text itself also gives 196 passed) |
| Differential: documents | `tests/test_differential.py` | 4,000 seeded random documents with random settings and widths; 400 runs comparing the pieces sent to an `out` callback; a reused instance; 300 hypothesis examples over tokens and settings | 11 tests pass |
| Differential: helpers | `tests/test_differential_utils.py` | every `utils` function on random input (result or exception type), every `config` constant, and a changed `config.UNIFIABLE` | 7 tests pass |
| Regression: `<pre>` in a quoted list | `crates/scribal-core/tests/pre_in_quoted_list.rs` | 10 inputs × 2 widths around the one difference fuzzing found, expected values from html2text | 1 test passes |
| Rust unit tests | `crates/scribal-core/src/**` and `tests/units.rs` | the tokenizer, the URL joining, the wrapping, the escaping, the table padding and the link rules, each tested directly | 8 + 22 pass |
| Rust property tests | `crates/scribal-core/tests/props.rs` | no panic on 2,000 random documents under random settings, nor on arbitrary text; `handle` equals the staged `feed`, `finish`, `optwrap` chain; `urljoin` with an empty base is the identity | 4 pass |
| COMPAT coverage | `tests/test_compat_doc.py` | every setting, CLI flag, `config` constant, `utils` function and public name has a row in `docs/compat/` | 5 pass |
| Settings order | `python/scribal/_settings.py` | importing `scribal` fails if the Python settings table and the extension disagree on the order | import succeeds |
| Guards | `scripts/guards.sh` | tracked source and docs files of at most 250 lines; `#![forbid(unsafe_code)]` in both crates and no other `unsafe` | all clear |
| Benchmark equality | `bench/run.py` | before anything is timed, scribal's output must equal html2text's for every benchmark document | identical on all 4 workloads |
| Benchmark charts | `scripts/bench-charts.mjs --check` | the charts and the table in 05-bench match the results file | current |

Fuzzing outside the committed tests also compared scribal with html2text. It ran more
than 100,000 seeded documents from four generators (dense settings, Google Docs styles, long
documents with comments, doctypes, CDATA and entities, and images), every BMP character, and
the `out` callback's pieces. It found one difference: an empty `<pre>` in a list in a block
quote. That is fixed, and was followed by these searches, all of which found no difference:
- 20,000 differential documents (`SCRIBAL_DIFF_CASES=20000`)
- 90,000 more fuzz documents from fresh seeds
- every sequence of up to four tokens from the block quote, list and `<pre>` family, under four
  settings and two widths (433,920 comparisons)

## Negative controls

A check that cannot fail proves nothing. For each check, one control broke the code or the
data it guards, ran the check, and restored the file. For each control the record shows three
things: the mutation was in the file, the check failed, and afterwards the file matched its
original SHA-256 again. When the mutation was in Rust code that Python tests use, the
extension was rebuilt after the mutation and again after the restore.

| Check | Mutation | Check result while broken |
|---|---|---|
| Golden corpus (Rust) | `&mdash;` written as `-` instead of `--` | `golden_corpus_matches` failed, exit 101 |
| Golden corpus (Python) | the same | 3 failed: 2 golden lines and 1 CLI line |
| CLI corpus | one word removed from the `--pad-tables` help text | 2 failed (`-h`, `--help`) |
| Differential: documents | a nested `<ul>` item indented by one space instead of two | 9 of 11 failed |
| Differential: helpers | `utils.skipwrap('')` returns `False` instead of raising `IndexError` | `test_escaping_and_wrapping` failed |
| Regression: `<pre>` in a quoted list | the fix reverted, so the quote prefix again follows the data | 1 failed; 20 cases report their want and got |
| Rust property tests | an `assert!` that fails on a nested `<q>` | `never_panics` and the staged-chain test failed; proptest shrank the input to `"<q><q>"` |
| Rust unit tests | `escape_md` stops escaping `)` | 2 failed (`links_escape_url_and_title` and the escape_md test) |
| COMPAT coverage | the `pad_tables` row deleted from `docs/compat/settings.md` | 1 failed |
| Settings order | two entries of the settings table swapped | `import scribal` raised `ImportError` |
| Guards: unsafe | a line `// unsafe { }` added to `text/mod.rs` | 1 guard failure, exit 1 |
| Guards: length | `tests/htmlgen.py` grown to 254 lines | 1 guard failure, exit 1 |
| Upstream runner | one hex digit of the pinned SHA-256 changed | `checksum mismatch`, exit 1, before any test ran |
| Benchmark equality | the installed scribal's `strong_mark` default changed to `*!` | `scribal and html2text differ on wikipedia document 0`, exit 1, nothing timed or written |
| Benchmark load gate | limit 0 and no wait | `1-minute load is 6.08 (limit 0.0); not benchmarking`, exit 1 |
| Benchmark charts | one cell of the generated table edited | `stale: docs/design/05-bench.md`, exit 1 |
| CI differential job | a fake `html2text` with another version on `PYTHONPATH` | the tests were skipped, and the job's grep for `skipped` fails the step |

Two things a restore does not undo, both found while running these controls:

- **The proptest regression file.** A failing property test appends its shrunk input to
  `props.proptest-regressions`. Those lines were reverted along with the mutation.
- **Bytecode caches.** Swapping two lines of the settings table keeps the file's size, and the
  restore happened within the same second. The stale `.pyc` still looked valid, so the next
  import ran the swapped table. The `__pycache__` directories were cleared, and the whole
  suite was run again from clean: 3,824 passed.
