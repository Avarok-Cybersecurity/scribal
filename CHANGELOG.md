# Changelog

All notable changes to scribal are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.2] - 2027-01-02

### Fixed

- Long runs of blank lines, unclosed links, `@import` rules, style rules and references inside an unclosed `<title>` take
  time in proportion to their length. Before, each searched the rest of the text again: one megabyte of blank lines took
  minutes. The output is the same. Fuzzing found them, with a new target that repeats short fragments.

### Added

- Three fuzz targets, run on every change and every week (`fuzz/`, [docs/DESIGN.md](docs/DESIGN.md#fuzzing)).

## [0.1.1] - 2026-12-24

### Changed

- Published on PyPI as scribal-md (`pip install scribal-md`). The module, the import
  (`import scribal`) and the `scribal` command are unchanged.

## [0.1.0] - 2026-12-24

### Added

- The html2text 2025.4.15 interface: `html2text()`, `HTML2Text` with all 35 settings and
  `tag_callback`, the `config`, `utils` and `elements` modules, and the `scribal` command
  with html2text's flags.
- A Rust core: a port of CPython 3.13.3's `html.parser` tokenizer and a single-pass writer;
  the GIL is released during conversion.
- Proof: html2text's own test suite (196 tests) run in CI, 3,731 recorded behaviours, 70
  command-line cases, differential tests against html2text, property tests.
- Benchmarks against html2text, markdownify and html-to-markdown.

[Unreleased]: https://github.com/Avarok-Cybersecurity/scribal/compare/v0.1.2...HEAD
[0.1.2]: https://github.com/Avarok-Cybersecurity/scribal/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/Avarok-Cybersecurity/scribal/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Avarok-Cybersecurity/scribal/releases/tag/v0.1.0
