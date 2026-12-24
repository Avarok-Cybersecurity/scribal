# 03 — Speed thesis

Where html2text spends its time, the mechanism scribal uses instead, and the predicted result.

## Where the reference spends its time

Black-box measurements of html2text 2025.4.15 (vetting and docs/spec/performance-claims.md,
Apple M3 Max, CPython 3.13): 4.8-12 MB/s on real 0.8-3 MB pages, 1.7-2.5 MB/s on text-heavy
input. About half of the time is CPython's pure-Python `html.parser` tokenizer; the rest is
per-token handler dispatch and string building. Reference-style links grow quadratically
(20,000 links: 14.9 s, against 0.23 s inline). Being pure Python, it cannot use a second core
for a second document within one process.

## Mechanism

1. **Tokenizer in Rust.** A port of CPython 3.13.3's `html.parser` state machine over `&str`
   byte offsets, no per-token objects, `memchr` scanning for `<` and `&`.
2. **Writer in Rust.** Output built in one `String` with the wrapping, escaping and link rules
   applied in a single pass; reference links kept in an index map (linear, not quadratic).
3. **One boundary crossing.** Settings read once per document; GIL released while converting.

## Prediction

Single-threaded: ≥ 5× on real pages (Wikipedia-sized), ≥ 10× on text-heavy input; the
reference-links case becomes linear. Multi-threaded (N Python threads, one document each):
html2text stays at one core while scribal scales, so the ratio grows with N.
