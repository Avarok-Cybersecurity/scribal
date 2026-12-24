# REFRESH — pypi:html2text

Project name **scribal** (PyPI `scribal`, repo Avarok-Cybersecurity/scribal, site scribal.avarok.net).
Started 2026-12-24: chosen for its direct reach (15.9M downloads a month) and a measurable speed
thesis.

## Target facts (phase 0, 2026-12-24)
- PyPI `html2text` 2025.4.15, LICENSE file GPL-3.0-or-later (vetting read the licence file).
- Reach: 15.9M downloads/month (vetting, 2026-12-24); scan.mjs 13.1M.
- Pure Python on the standard library's `html.parser` (PSF licence, permissive) and `textwrap`.
- Public API (vetting, docs only): `html2text.html2text(html, baseurl, bodywidth)`, class
  `HTML2Text` with about 73 public settings, a CLI with about 36 flags.
- Test suite: 74 `.html` inputs with expected `.md` outputs; runnable black-box in CI from a
  pinned fetch, never committed, never read by implementers.
- Black-box speed (vetting, Apple M3 Max): 4.8-11.5 MB/s on 0.8-3 MB real pages; about half the
  time is in the stdlib tokenizer.

**Phase 0 gate: GO.** Mechanism: a Rust port of the (permissive, PSF) `html.parser` tokenizer
and a Rust writer reproducing html2text's output rules from the clean-room spec, exposed to
Python through PyO3; no per-token Python objects. Predicted 5-15× single-threaded on real pages;
a batch API can add threads.

## Licence verdict (phase 1)
GPL-3.0-or-later (strong copyleft) → **full clean room** (references/clean-room.md §1).
- Spec agent: a separate Opus agent (dirty side) writes docs/spec/ + SOURCES.md from html2text's
  docs, README, ChangeLog, issues, type information and black-box behaviour of the installed
  package. It reads no implementation or test source.
- Implementer: this agent and its implementation subagents (clean side) use docs/spec/, the HTML
  standards, and permissive references: CPython's `html/parser.py`, `_markupbase.py`,
  `html/entities.py` and `textwrap.py` (PSF-2.0). Never html2text's repository, sdist, wheel or
  site-packages files, nor its tests.
- html2text's test suite runs only in CI from a pinned fetch; implementers see pass/fail and
  assertion diffs of our output only.

## Phase 2 — name (2026-12-24)
| Candidate | PyPI | crates.io | repo | subdomain | note |
|---|---|---|---|---|---|
| quill, sieve, prosaic, quire | taken | taken | free | none | |
| markwell, marksmith, tomark | taken | free | free | none | |
| plaintext, scrivo | free | taken | free | none | |
| inkdown, htmark, downmark, mdlift, glyphdown | free | free | free | none | weaker |
| **scribal** | free | free | free | none | chosen: a scribe copying a page into plain text; web search: no software of that name |
No name resembling "html2text" (clean-room.md §3).

## Phase 2 — brand (2026-12-24)
Mark: an HTML chevron `<` in the shared purple, then a heading bar (accent) and two body lines
(purple): markup becoming plain structured text. scripts/brand-mark.mjs from assets/palette.json;
viewed at 16 and 256 px. og-image by scripts/brand-og.mjs, checked visually.
Accent: fuchsia, light #a21caf / dark #f0abfc (distinct from every sibling, incl. tinto's blue).
contrastTable: 140 rows, 0 failing, assertContrast ok; accent minimum light 5.49:1
(glass/orb1), dark 6.85:1 (glass/orb2).

## Gates
| Phase | Gate | State | Evidence |
|---|---|---|---|
| 0 | mechanism + small API | green | this file |
| 1 | licence verdict; spec before code | green | spec PR #1 merged (25d6514) before any code; 3,731 golden + 70 CLI cases, 196-test upstream suite located |
| 2 | name free; contrast passes | green | above; assets/ |
| 3 | design written before code | green | docs/DESIGN.md, docs/design/03-speed.md (implementer's first input) |
| 4-5 | TDD build; fidelity | green | golden 3,731/3,731, CLI 70/70, 3,824 pytest, 35 Rust tests, upstream suite 196 passed (re-run by me on a fresh wheel); differential 24,000 docs + 433,920 exhaustive short sequences, 0 differences; one fuzz mismatch fixed in 79836ec |
| 6 | beat target 1T and MT, same output | green | wikipedia 15.81x (1T), 51.05x (4T), 117.50x (16T) vs html2text 2025.4.15; bench/results/2026-12-24-apple-m3-max.jsonl; equality checked before timing |
| 7 | repo filled out | green | check-repo.sh: complete; PR #2 merged on 29/29 green (baa78b4) |
| 8 | site | green (deploy step red) | scribal.avarok.net serves /, llms.txt, sitemap, robots, docs, markdown twins (200, br, CSP, HSTS); site run 51571782540 failed only at the zone step: Cloudflare http_response_compression phase full (11 of 10 rules), owner item |
| 9 | release pipeline | ready | release.yml (wheels x6, sdist, wheel on 3.9-3.13, OIDC publish); env `pypi` (v* tags); tag v0.1.0 signed on baa78b4 |
| 10 | launch | partial | repo public; footers merged in all 10 sibling repos; career.json (tbraun96#24); PyPI waits for the owner's pending publisher |

## Roles
- Spec agent: separate Opus agent (dirty side). Disclosed in docs/spec/SOURCES.md: early uncaught tracebacks printed a few html2text source lines to the spec agent's terminal; the spec uses only exception types and messages, and the harness was changed to print only those. The implementer never saw them.
- Implementer: the lead agent and its implementation subagents (clean side).

## Negative controls
16 recorded in docs/design/04-proof.md plus the pre-in-quoted-list regression (79836ec).

## Release route
PyPI trusted publishing via release.yml (environment `pypi`, v* tags). A brand-new PyPI project
needs a pending publisher, which only the owner can add (registries.md): owner launch list.

## Decision (2026-12-24): parser revision follows the interpreter
CI (CPython 3.13.18) found that html2text's output depends on the interpreter's stdlib
html.parser, which CPython changed in 3.13.4/.6/.8/.10/.18 and in backports to 3.9-3.12. On 3.13.11,
731 of 4,000 random documents differ from 3.13.3 behaviour, and html2text itself disagrees with 44
of its own 3.13.3 golden cases. Decision: scribal ports each PSF html.parser revision and selects it
by sys.version_info (one table), so it matches html2text on the interpreter it runs on; goldens stay
pinned to 3.13.3; the differential runs on the newest patch of every supported line.

## Launch (2026-12-24)
- Owner: add the PyPI pending publisher (project `scribal`, owner Avarok-Cybersecurity, repo
  `scribal`, workflow `release.yml`, environment `pypi`), then publish the GitHub release `v0.1.0`
  (that event runs release.yml and publishes).
- Owner: the Cloudflare zone's response-compression phase holds 10 rules, one per project site;
  consolidate them (one rule over all hostnames) so new sites' zone step passes.
- Announcement kit: ~/Downloads/release-scribal/ (hold until PyPI publish).
