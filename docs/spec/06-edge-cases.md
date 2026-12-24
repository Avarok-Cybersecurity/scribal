# 06 — Edge cases

## Empty and trivial input

`handle('')` returns `'\n\n'` with the default width: the raw text is `'\n'`, which splits
into two empty lines, and each adds one `\n`. With `bodywidth=0` it returns `'\n'`. Whitespace-only input behaves the same.

```text
""
    -> "\n\n"
""  [bodywidth=0]
    -> "\n"
"   "
    -> "\n\n"
"<p></p>"
    -> "\n\n"
"<script>x</script"
    -> "\n"
"<br>"
    -> "  \n\n"
"\u0000a\fb\r\nc"
    -> "\u0000a b c\n\n"
```

## Argument and type errors (library)

| Call | Result |
|---|---|
| `html2text(b'<p>x</p>')` (bytes) | `TypeError: a bytes-like object is required, not 'str'` |
| `html2text(None)` | `AttributeError: 'NoneType' object has no attribute 'replace'` |
| `html2text(123)` | `AttributeError: 'int' object has no attribute 'replace'` |
| `html2text(s, bodywidth=-1)` (any negative width, and a non-empty paragraph) | `ValueError: invalid width -1 (must be > 0)` (from textwrap) |
| `html2text(s, bodywidth=None)` | uses `config.BODY_WIDTH` (78) |
| `HTML2Text(bodywidth=False)` / `0` | no wrapping |
| `HTML2Text(bodywidth='10')` | `TypeError: '<=' not supported between instances of 'str' and 'int'` |
| `html2text(s, baseurl=None)` | works; relative hrefs are left alone |
| `pad_tables=True` with a table nested in a table | `IndexError` |
| `utils.list_numbering_start({'start': None})`, `element_style` with `None` values | `AssertionError` |

A width of 1 works: every word goes on its own line (`'aaa\nbbb\n\n'`).

## Instance reuse and state

An `HTML2Text` object can be called more than once, and some state carries over between
`handle()` calls:

- **Reference numbering continues.** Deduplication does not. A link in the second call gets
  a new number even when its URL was numbered in the first call. Definitions written in an
  earlier call are not repeated.
- **The hidden-content counter carries over.** After a stray `</script>`, every later
  `handle()` on that instance returns `'\n'` until a `<script>`/`<style>`/`<head>` start tag
  brings the counter back to 0.
- Open emphasis does not leak: `handle('<b>open')` then `handle('x')` gives `'x\n\n'`.
- Abbreviation definitions, the list stack and blockquote depth are not observable across
  calls in normal use.

```text
"<a href=\"http://a/\">x</a>"  [inline_links=false]
    -> "[x][1]\n\n   [1]: http://a/\n\n"
```

Sequence: `h.handle('<a href="http://a/">x</a>')` → `'[x][1]\n\n   [1]: http://a/\n\n'`, then
`h.handle('<a href="http://b/">y</a><a href="http://a/">z</a>')` →
`'[y][2][z][3]\n\n   [2]: http://b/\n\n   [3]: http://a/\n\n'`.

## Streaming interface

- `feed(data)` may be called any number of times with pieces of a document, split anywhere,
  even inside a tag. The result equals feeding the whole string.
- `close()` returns `None`. A second `close()` also returns `None`.
- `finish()` closes the parser and returns the **raw** text (before wrapping). After
  `feed('<p>a')`, `finish()` returns `'a\n'`.
- `handle(data)` = `feed(data)`, then `finish()`, then `optwrap` (and then table padding when
  `pad_tables` is set).

## The `out` callback

`HTML2Text(out=callable)` sends every raw output piece to the callable instead of
collecting it. `handle()` then sees empty raw text and returns `optwrap('')`: `'\n'`
when wrapping is on, `''` with `bodywidth=0`. Joined, the pieces equal the raw text
`finish()` would have returned. The pieces are emitted in order, and the final piece is
`''`. Their exact boundaries are observable (marks, markers, newlines and text are
separate pieces) but are not part of the contract this spec fixes. Example:
`handle('<p>a <b>b</b></p><ul><li>c</li></ul>')` with `out=list.append` returns `'\n'` and
appends `['a ', '**', 'b', '**', '\n\n', '  ', '* ', 'c', '\n', '\n', '\n', '']`.

## Hidden-content counter pitfalls

```text
"a</script>b"
    -> "a\n\n"
"a</style>b<style>x</style>c"
    -> "ax\n\n"
"a</head>b<head>c</head>d"
    -> "ac\n\n"
"<head><title>t</title></head><body>b</body>"
    -> "b\n\n"
"<script>a</script>b<script>c"
    -> "b\n\n"
"<style>a</style><p>b</p>"
    -> "b\n\n"
```

## Lists, tables and blank-line quirks (raw)

Ends of lists and tables write explicit newlines that the paragraph logic does not merge.
Wrapping hides most of this, but with `bodywidth=0` it shows:

```text
"<ul><li>b</li></ul><h1>a</h1>"  [bodywidth=0]
    -> "  * b\n\n\n\n# a\n"
"<pre>p</pre><ul><li>a</li></ul>"  [bodywidth=0]
    -> "\n    p\n\n  * a\n\n\n"
"<ul><li>a<blockquote>q<br>r</blockquote>s</li></ul>"  [bodywidth=0]
    -> "  * a\n\n> q  \n> r\n\ns\n\n\n"
"<blockquote><ul><li>a<ul><li>b</li></ul></li></ul></blockquote>"  [bodywidth=0]
    -> ">   * a\n>     * b\n> \n\n"
"<blockquote><table><tr><td>a</td><td>b</td></tr></table></blockquote>"  [bodywidth=0]
    -> "> a| b  \n> ---|---\n"
"<dl><dt>a</dt><dd>b</dd><dt>c</dt><dd>d</dd></dl><p>e</p>"  [bodywidth=0]
    -> "a\n    b\nc\n    d\n\ne\n"
"<table><tr><td>a</td></tr></table><p>b</p>"  [bodywidth=0]
    -> "a  \n---  \n  \nb\n"
```

## Deep and large input (measured, CPython 3.13.3, Apple M3 Max)

| Input | Time | Note |
|---|---|---|
| 50 000 nested `<div>` | 0.19 s | no recursion limit |
| 5 000 nested `<ul><li>` | 1.4 s | output is 25 MB because indentation grows with depth |
| one 5 MB word | 0.36 s | not broken by wrapping |
| 4 MB flat list | 2.2 s | |
| 20 000 reference-mode links (distinct URLs) | 14.9 s | grows with the square of the link count |

None of these raise. An implementation should match the output and may be faster (see
`performance-claims.md`).

## Behaviour this spec could not pin down exactly

- A closed-form rule for emphasis spacing in deeply nested or adjacent cases. Rules 1–4 in
  `04-inline.md` match every probe in `golden.jsonl`, but are inferred from observation.
- The full raw blank-line algorithm around list ends, `<pre>`, tables and blockquotes is
  given by examples (`block-raw`, `ws-raw`, `malformed-raw` golden tags), not by a model.
- `google_doc` paragraph and list interplay beyond the recorded `gdoc*` cases.
- Tokeniser corner cases depend on the CPython `html.parser` version. The golden outputs
  were recorded with 3.13.3. Later CPython releases changed handling of some malformed
  comments, `</` sequences and script-end detection.
