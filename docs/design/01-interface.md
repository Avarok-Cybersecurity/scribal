# 01 — Interface

scribal reproduces the public interface of html2text 2025.4.15 as the specification in
[`docs/spec/`](../spec/00-overview.md) describes it. That covers the module function, the
`HTML2Text` class and its 35 settings, the `config`, `utils` and `elements` modules, and the
command-line interface. Each name is listed, with any difference, in [COMPAT.md](../COMPAT.md).

## What "same" means

Given the same input, settings and width, scribal returns the same `str` as html2text, byte for
byte. This holds for:

- the module function `html2text(html, baseurl, bodywidth)`
- `HTML2Text.handle`, and the `feed` then `finish` sequence (chunk boundaries may fall
  anywhere)
- an `out` callback, which receives the same pieces in the same order
- `optwrap` and every `utils` helper
- the CLI's stdout, stderr and exit status
- a reused instance: open tags and the reference-link counter carry over between `handle()`
  calls
- a `tag_callback`, which is called with the same arguments, at the same points, and can
  write with `o`, `p`, `pbr` and `soft_br`

Errors match too. A negative `body_width` raises the same exception, and the CLI's decoding
errors print the same warning and traceback text.

## Migration

```python
import scribal as html2text

text = html2text.html2text(page)
h = html2text.HTML2Text(baseurl="https://example.org/")
h.ignore_images = True
text = h.handle(page)
```

The command is `scribal` and takes html2text's flags.

## What is not part of the interface

html2text's other instance attributes (about 45 of them, such as `astack`, `p_p` and
`quiet`) are parser state, and the specification says their contents are not part of the
contract. scribal keeps that state in Rust. It exposes five of these as read-only properties
and leaves the rest out (COMPAT.md, "The differences").

## Settings: one table

`python/scribal/_settings.py` holds one table with each setting's name and the source of its
default (a `config` constant, or a fixed value). Three things read it:

- the `HTML2Text` constructor, which sets the defaults
- the CLI, which uses the defaults of its value-taking options
- the extension module, which receives the values as a tuple in the table's order

The extension module also holds the names in that order. Importing `scribal` fails when the
two orders disagree.
