# Performance claims and baseline measurements

## What upstream claims

html2text makes no throughput or speed claims in its README, docs or PyPI description.
Its pitch is correctness and readability ("converts a page of HTML into clean, easy-to-read plain ASCII
text. Better yet, that ASCII also happens to be valid Markdown"). The ChangeLog has only these performance- or
resource-related entries:

| Release | Entry (verbatim) |
|---|---|
| 2020.1.16 | "Performance improvements when ``wrap_links`` is ``False`` (the default)." |
| 2019.9.26 | "Fix memory leak when processing a document containing a ``<abbr>`` tag." |
| 2014.7.3 | "Fix #13:  memory leak in using ``handle`` while keeping the old instance of ``html2text``." |
| 2014.9.7 | "Fix ``unicode``/``type`` error in memory leak unit-test." |

(The 2020.1.16 entry says `wrap_links` False is the default. In 2025.4.15 the default is
`True`: see `01-api.md`.)

The upstream test suite has a file named `test_memleak.py` (see `test-suite.md`; its content
was not read). Its name and the ChangeLog entries above suggest it guards those leaks.

## Baseline: html2text 2025.4.15 on CPython 3.13.3

Machine: Apple M3 Max, macOS, single process, best of 3 runs, `html2text.html2text(data)` with
default settings. Input size is the UTF-8 byte length.

| Input | Size | Best time | Throughput |
|---|---|---|---|
| Wikipedia "HTML" article | 0.806 MB | 0.085 s | 9.4 MB/s |
| Wikipedia "Markdown" article | 0.336 MB | 0.033 s | 10.3 MB/s |
| Wikipedia "Python (programming language)" | 1.016 MB | 0.092 s | 11.0 MB/s |
| Wikipedia "United States" | 3.038 MB | 0.259 s | 11.7 MB/s |
| synthetic paragraphs (bold, link, entity per paragraph) | 1.000 MB | 0.405 s | 2.5 MB/s |
| synthetic table, 20 000 rows × 3 cells | 0.980 MB | 0.553 s | 1.8 MB/s |
| synthetic list, 40 000 items with `<em>` | 0.960 MB | 0.579 s | 1.7 MB/s |

Wikipedia pages are fast per byte because much of their weight is `<script>`/`<style>`,
attributes and markup that produces no output. Text-dense input runs at roughly 2 MB/s.
Across runs on different days, the numbers varied by about ±10%.

Page sources (fetched once as rendered HTML for measurement, not redistributed):

- https://en.wikipedia.org/wiki/HTML
- https://en.wikipedia.org/wiki/Markdown
- https://en.wikipedia.org/wiki/Python_(programming_language)
- https://en.wikipedia.org/wiki/United_States

Synthetic inputs (reproducible):
- paragraphs: `<p>Lorem <b>ipsum</b> dolor sit <a href="http://e.com/x">amet</a>,
  consectetur &amp; adipiscing elit.</p>\n` repeated to 1 MB;
- table: `<table>` + `<tr><td>cell</td><td>cell two</td><td>3</td></tr>` × 20 000 +
  `</table>`;
- list: `<ul>` + `<li>item <em>x</em></li>` × 40 000 + `</ul>`.

## Scaling hazards in the original

| Case | Measurement | Growth |
|---|---|---|
| reference-mode links (`inline_links=False`), distinct URLs | 2 500 → 0.28 s, 5 000 → 1.03 s, 10 000 → 3.94 s, 20 000 → 14.9 s | quadratic |
| same links, inline mode | 5 000 → 0.06 s, 10 000 → 0.12 s, 20 000 → 0.23 s | linear |
| 5 000 nested lists | 1.4 s, 25 MB output | linear in output size |
| 50 000 nested `<div>` | 0.19 s | linear |
| one 5 MB word | 0.36 s | linear |

A reimplementation can claim a speed-up only against these baselines, measured on the
same machine with the same inputs, and only when its output is byte-identical (all of
`golden.jsonl` passes). Fixing the quadratic reference-link case must keep the same numbering
and deduplication (by joined URL plus title, within one `handle()` call; numbering continues
across calls, see `06-edge-cases.md`).
