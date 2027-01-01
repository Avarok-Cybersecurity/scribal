# Announcing scribal 0.1.0: a drop-in replacement for html2text that converts 15.8× faster

scribal 0.1.0 is a drop-in replacement for the Python package html2text 2025.4.15: it converts real Wikipedia articles to Markdown-structured text 15.8× faster than html2text on one thread (166 MB/s against 10.5 MB/s, Apple M3 Max, Python 3.13.3), with byte-for-byte the same output.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the Citadel Protocol. Published 2026-12-24.

scribal turns HTML into plain text that is also readable Markdown, under the same `html2text()`
function, `HTML2Text` class, 35 settings, `config`, `utils` and `elements` modules, command-line
flags and output as [html2text](https://pypi.org/project/html2text/) 2025.4.15. html2text's own
196-test suite passes unmodified against it. The core is written in Rust and releases the GIL while
it converts, so on 16 threads scribal is 117× faster than html2text. Install it with
`pip install scribal-md==0.1.1` ([PyPI](https://pypi.org/project/scribal-md/)); it needs CPython 3.9 or newer, has
no runtime dependencies, and is licensed MIT OR Apache-2.0.

## What is scribal?

scribal converts HTML into Markdown-structured text: headings become `#` lines, emphasis `_x_` and
`**x**`, links `[text](url)` or reference links, and lists, pipe tables and re-wrapped paragraphs
follow. That is the job html2text does when web pages are fed to search indexes, mail clients and
language models, and scribal does it with html2text's interface and html2text's output.

```python
import scribal

print(scribal.html2text("<h1>Title</h1><p>Some <b>bold</b> text and <a href='/x'>a link</a>.</p>",
                        baseurl="https://example.com"))

h = scribal.HTML2Text()
h.ignore_links = True
h.body_width = 0          # no re-wrapping
print(h.handle("<ul><li>one</li><li>two</li></ul>"))
```

From the shell: `scribal page.html`, or `curl -s https://example.com | scribal --ignore-images`.

scribal is an independent implementation of html2text 2025.4.15's public interface, written from a
behavioural specification of it. It contains no code from html2text, and owes that interface and the
test suite it is checked against to html2text and its authors.

## How do I switch from html2text to scribal?

Change one import. Nothing else has to change:

```diff
- import html2text
+ import scribal as html2text
```

In `requirements.txt`, replace `html2text==2025.4.15` with `scribal-md==0.1.1`. The command is
`scribal` instead of `html2text`, with the same flags and the same output. Every public name,
setting, constant and flag has a row in [the compatibility notes](https://scribal.avarok.net/docs/compat/),
including the few documented differences: the version attributes, the command name, and converter
state that lives in the Rust core rather than in Python attributes.

## How much faster is scribal than html2text?

On one thread, 15.8× on four real Wikipedia articles, 13.7× on a text-heavy document and 3.6× on
many small fragments. On 20,000 reference-style links, where html2text's cost grows quadratically,
scribal takes 16 ms against 11 s. On 4 threads the Wikipedia articles convert 51× faster, and on 16
threads 117×, because html2text, being pure Python, stays on one core.

| workload | threads | scribal 0.1.0 | ms/doc | html2text 2025.4.15 | ms/doc | scribal × |
|---|---:|---:|---:|---:|---:|---:|
| Wikipedia articles | 1 | 166 MB/s | 7.93 ms | 10.5 MB/s | 125 ms | 15.81× |
| text-heavy document | 1 | 60.5 MB/s | 33.1 ms | 4.43 MB/s | 451 ms | 13.65× |
| small fragments | 1 | 7.60 MB/s | 8.82 µs | 2.09 MB/s | 32.0 µs | 3.63× |
| 20,000 reference links | 1 | 67.5 MB/s | 16.3 ms | 0.10 MB/s | 11,094 ms | 682.44× |
| Wikipedia articles | 4 | 537 MB/s | 9.84 ms | 10.5 MB/s | 502 ms | 51.05× |
| Wikipedia articles | 16 | 1,210 MB/s | 17.5 ms | 10.3 MB/s | 2,053 ms | 117.50× |

MB/s counts the UTF-8 bytes of HTML converted by all threads together; ms/doc is wall time per
document in one thread. "scribal ×" is scribal's MB/s divided by the other library's; above 1× means
scribal is faster. The four articles are Python
(programming language), Rust (programming language), Albert Einstein and World War II, fetched at
pinned revisions and checked against a recorded SHA-256.

## Is scribal faster than html-to-markdown and markdownify?

Faster than markdownify 1.2.4 on every workload, and faster than
[html-to-markdown](https://pypi.org/project/html-to-markdown/) 4.1.1 on every whole document, but
not on tiny fragments. Both have their own APIs and produce different Markdown from html2text, so
only scribal's output was checked for equality.

| workload | threads | scribal 0.1.0 | html-to-markdown 4.1.1 | scribal × | markdownify 1.2.4 | scribal × |
|---|---:|---:|---:|---:|---:|---:|
| Wikipedia articles | 1 | 166 MB/s | 27.4 MB/s | 6.09× | 5.34 MB/s | 31.17× |
| text-heavy document | 1 | 60.5 MB/s | 43.2 MB/s | 1.40× | 4.51 MB/s | 13.41× |
| small fragments | 1 | 7.60 MB/s | 10.9 MB/s | 0.70× | 0.84 MB/s | 9.02× |
| 20,000 reference links | 1 | 67.5 MB/s | 26.9 MB/s | 2.51× | 2.37 MB/s | 28.47× |
| Wikipedia articles | 16 | 1,210 MB/s | 257 MB/s | 4.72× | 4.76 MB/s | 254.06× |

html-to-markdown also has a Rust core, and on 20,000 small snippets it is faster than scribal (6.16 µs
against 8.82 µs a call). For an input that small, html2text's interface costs scribal a few
microseconds a call: an `HTML2Text` instance, its 35 settings and one crossing into Rust.
html-to-markdown is a good choice for new code that wants its output. scribal is for code already
written against html2text, which keeps html2text's API and output and gets faster.

| library | version measured | API | licence | how it converts |
|---|---|---|---|---|
| scribal | 0.1.0 | html2text 2025.4 | MIT OR Apache-2.0 | Rust tokenizer and writer, one call per document, GIL released |
| html2text | 2025.4.15 | html2text | GPL-3.0-or-later | pure Python on `html.parser`, a handler call per tag |
| markdownify | 1.2.4 | its own | MIT | BeautifulSoup tree, then a Python walk |
| html-to-markdown | 4.1.1 | its own | MIT | Rust core; different output rules |

## Why is it faster?

html2text is pure Python. About half of its time goes to the standard library's Python HTML
tokenizer, and the rest to a handler call for every tag. scribal does both in Rust:

- **One crossing per document.** `HTML2Text.handle()` reads the instance's settings once and passes
  them, with the HTML string, to the Rust core in one call.
- **A tokenizer in Rust.** The core is a port of CPython's `html.parser` state machine, in the
  revision the running Python ships, because html2text's output depends on that parser's leniency.
- **One pass into one string.** Block structure, list nesting, emphasis spacing, links, Markdown
  escaping and re-wrapping at `body_width` are rendered in a single pass.
- **Reference links in an index map**, so a page of 20,000 links is linear rather than quadratic.
- **The GIL is released** while converting, so a `ThreadPoolExecutor` scales across cores.
  `tag_callback`, the one per-tag Python hook, is called back only when it is set.

The design is written up in [the design notes](https://scribal.avarok.net/docs/design/).

## Why does the Python version matter?

html2text tokenizes with the standard library's `html.parser`, and CPython has changed that module
in patch releases, with backports to 3.9, 3.10, 3.11 and 3.12. So html2text's output for the same
input depends on the interpreter: on 3.13.11, 731 of 4,000 random documents convert differently than
on 3.13.3.

scribal reproduces the 11 distinct revisions of `html.parser` that CPython shipped from 3.9.0 to
3.15.3 and picks one by `sys.version_info`, so it gives what html2text gives on the interpreter it
runs on. `scribal._parser_revision` names the revision in use. On a release newer than the table, or
a pre-release, `scribal._parser_revision_checked` is `False`.

## How do we know the output is identical?

- **html2text's own tests.** html2text 2025.4.15's test suite runs unmodified against scribal in CI.
  All 196 tests pass on CPython 3.9.25, 3.13.3, 3.13.18 and 3.14.11.
- **A behaviour corpus.** 3,731 recorded behaviours of html2text, with settings, widths and base
  URLs, and 70 command-line cases (stdout, stderr and exit status) run as tests.
- **Differential tests.** Random documents with random settings are converted by both libraries and
  compared: 70,000 on each of 18 interpreters, with no difference. Those interpreters cover every
  `html.parser` revision but 3.9.0, of which no build exists; it was checked indirectly. An exhaustive search of short block-quote, list and `<pre>` sequences found none either.
- **The benchmark itself.** Before anything is timed, scribal's output must equal html2text's on
  every benchmark document, or the run stops.
- **Negative controls.** Each check was run once against deliberately broken code or data and shown
  to fail. The record is in [the proof chapter](https://scribal.avarok.net/docs/design/04-proof/).

scribal ships one abi3 wheel per platform for CPython 3.9 or newer: Linux x86-64 and aarch64
(manylinux and musllinux), macOS arm64 and x86-64, and Windows x64. It is typed (`py.typed`).

## How was it measured?

Everything ran on one machine: an Apple M3 Max (16 cores, 64 GB), Darwin 27.2.0 arm64, with Python
3.13.3. `bench/run.py` measures scribal 0.1.0, html2text 2025.4.15, markdownify 1.2.4 and
html-to-markdown 4.1.1. scribal was installed from a release wheel.

Each cell is the median of 5 fresh processes. Each process converts every document once to warm up;
then its threads, released together by a barrier, each convert every document once, and the wall
time is taken. Before each process the run waits until the 1-minute load average is at most 8; the
highest load seen during the run was 7.51. The raw data is one JSON line per process in
[`bench/results/2026-12-24-apple-m3-max.jsonl`](https://github.com/Avarok-Cybersecurity/scribal/blob/HEAD/bench/results/2026-12-24-apple-m3-max.jsonl).
The method is in [the benchmark chapter](https://scribal.avarok.net/docs/design/05-bench/).

## What do these numbers not prove?

- **html-to-markdown is faster on tiny fragments** (0.70×). scribal is faster on every whole-document
  workload.
- **One machine.** Every number comes from one Apple M3 Max under macOS with Python 3.13.3. Linux and
  Windows wheels are built and tested in CI but were not benchmarked.
- **No known difference is not proof of none.** The suite, the corpus and the differential tests found
  no output difference; that does not prove there are none.
- **Distributions that backport parser fixes.** A Linux distribution that patches `html.parser` under
  an older CPython version number gets scribal's revision for that number, which may not match.
- **Changing `config` regular expressions at run time** changes html2text's behaviour but not
  scribal's. Setting defaults and `config.UNIFIABLE` do take effect in both.
- **It does not sanitise.** Link targets and text pass through, as in html2text. The Rust core forbids
  `unsafe` code and is linear in its input.

## Who builds scribal?

[scribal](https://scribal.avarok.net) is an open-source project of
[Avarok Cybersecurity](https://avarok.net), written by Thomas Braun. Avarok's main product is
[Citadel Workspace](https://work.avarok.net), a post-quantum, peer-to-peer collaborative workspace
built on the Citadel Protocol. scribal owes its interface and the test suite it is checked against to
html2text and its authors.

The source, issues and changelog are on
[GitHub](https://github.com/Avarok-Cybersecurity/scribal). Release notes and benchmark updates are
posted on [X at @tbraun96](https://x.com/tbraun96).
