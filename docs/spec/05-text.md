# 05 — Text: whitespace, wrapping, entities

## Whitespace (outside `<pre>`)

- The tokeniser delivers text in **chunks**: the text between two tags, or one entity or
  character reference. Within a chunk, each run of whitespace becomes one space. Whitespace
  here means Python's Unicode `\s` (this includes `\t \n \r \f \v`, U+00A0, U+2003, U+3000,
  U+2028, U+2029, U+0085). Zero-width characters (U+200B, U+FEFF) are not whitespace and
  are kept.
- Runs are **not** merged across chunk boundaries: `a <span> b</span>` → `a  b` (two
  spaces). One exception: a chunk that is only whitespace, right after a chunk that ended in
  whitespace, adds nothing (`a<span> </span>b` → `a b`).
- Whitespace at the start of an output line is dropped (`<p>  a</p>` → `a`). Trailing
  whitespace stays in the raw text, and the wrapping pass strips it from ordinary lines.
  List-item lines and other unwrapped lines keep it (`<li> a </li>` → `* a `).
- Character references that decode to whitespace (`&#32;`, `&#9;`, `&#10;`, `&#160;`)
  collapse like literal whitespace. The named entity `&nbsp;` does **not**: it becomes a
  plain space (U+00A0 when `unicode_snob`) that never merges with neighbours
  (`x &nbsp; y` → `x   y`) and is not dropped at line start.
- `\r\n` and `\r` are ordinary whitespace outside `<pre>`. Inside `<pre>`, they are copied
  through unchanged. Control characters (`\x00`, `\x01`, `\x1b`, `\x7f`) pass through.

```text
"a   b"
    -> "a b\n\n"
"a\n\nb"
    -> "a b\n\n"
"a <span> b</span>"
    -> "a  b\n\n"
"a<span> b </span> c"
    -> "a b  c\n\n"
"a  b"
    -> "a b\n\n"
"a&nbsp;&nbsp;b"
    -> "a  b\n\n"
"x &nbsp; y"
    -> "x   y\n\n"
"x&#32;&#32;y"
    -> "x y\n\n"
"<li> a </li>"
    -> "* a \n\n"
"  a  "  [bodywidth=0]
    -> "a \n"
"<p>a <br>b</p>"  [bodywidth=0]
    -> "a   \nb\n"
"a​b"
    -> "a​b\n\n"
```

## Wrapping: `optwrap(text)`

When `body_width` is `0` or `None`, the text is returned unchanged. Otherwise the text is
processed line by line (split on `\n`) and rebuilt. A counter `nl` (newlines just written)
starts at 0:

- **Empty line:** if `nl < 2`, write `\n` and add 1 to `nl`. Otherwise write nothing. This
  collapses blank-line runs.
- **Skipped line** (`skipwrap` is true, see below): write the line unchanged, then `\n`.
  Set `nl = 1`.
- **Other non-empty line:** wrap it with the semantics of Python's
  `textwrap.wrap(line, body_width, break_long_words=False, subsequent_indent=INDENT)`. All
  other textwrap defaults apply: tabs expanded to 8, whitespace characters replaced by
  spaces, breaks on hyphens, leading whitespace of the first line kept, whitespace dropped
  at break points. Only ASCII whitespace separates words, so U+00A0 and U+3000 never break.
  Join the pieces with `\n`, then end with:
  - `"  \n"` when the original line ends with two spaces (a hard break; `nl = 1`).
    `"x   "` → `"x  \n"`, and `"  "` → `"  \n"`;
  - otherwise `"\n"` when INDENT is non-empty (`nl = 1`);
  - otherwise `"\n\n"` (`nl = 2`).
  A line that wraps to nothing (a single space) writes just the terminator.
- INDENT is `'    '` (4 spaces) when the line starts with two spaces followed by
  `ul_item_mark`. It is `'> '` when the line starts with `'> '`. Otherwise it is empty.

**`skipwrap(line)`** is true, and the line is left alone, when the first matching rule says
so:
1. `wrap_links` is false and the line matches `config.RE_LINK` anywhere (`[..](..)`,
   `[..] (..)` or `[..]:..`);
2. the line starts with 4 spaces or a tab (code) → skip;
3. with `stripped = line.lstrip()`: if its first character is `-` or `*` and it does not
   start with `--` or `**` → skip exactly when `wrap_list_items` is false (otherwise wrap);
4. `stripped` starts with an ordered-list pattern (digits, `.`, whitespace) or an
   unordered pattern (`-`, `*` or `+`, then whitespace) → skip. This catches `1. ` lines and
   `+ ` items, which are never wrapped, even with `wrap_list_items`;
5. `wrap_tables` is false and the line contains ` | ` → skip;
6. otherwise wrap.

Consequences: nested `ul` items (4+ leading spaces), `ol` items and `+`-marked items are never
wrapped. Top-level `*`/`-` items wrap only with `wrap_list_items`, with continuation lines
indented by 4 when the marker is `ul_item_mark`. Headings wrap with no `#` on continuation
lines. Blockquote lines wrap with `> ` continuations. Long words and URLs are never broken
inside, but hyphenated words break after a hyphen. Escaped `1\.` lines wrap.

```text
"aaaa bbbb cccc"  [bodywidth=10]
    -> "aaaa bbbb\ncccc\n\n"
"a xxxxxxxxxxxxxxxxxxxxxxxxxxxxxx b"  [bodywidth=10]
    -> "a\nxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\nb\n\n"
"xxxxxxxxxxxxxxxxxxxx-yyyyy w0 w1 w2"  [bodywidth=15]
    -> "xxxxxxxxxxxxxxxxxxxx-\nyyyyy w0 w1 w2\n\n"
"<p>one two three four five six seven</p>"  [bodywidth=15]
    -> "one two three\nfour five six\nseven\n\n"
"<p>a b c d e<br>f g h i j k l m n o p</p>"  [bodywidth=10]
    -> "a b c d e  \nf g h i j\nk l m n o\np\n\n"
"<h2>w0 w1 w2 w3 w4 w5 w6 w7 w8</h2>"  [bodywidth=15]
    -> "## w0 w1 w2 w3\nw4 w5 w6 w7 w8\n\n"
"<blockquote>w0 w1 w2 w3 w4 w5 w6 w7 w8 w9</blockquote>"  [bodywidth=15]
    -> "> w0 w1 w2 w3\n> w4 w5 w6 w7\n> w8 w9\n\n"
"<ul><li>w0 w1 w2 w3 w4 w5 w6 w7 w8 w9</li></ul>"  [bodywidth=15]
    -> "  * w0 w1 w2 w3 w4 w5 w6 w7 w8 w9\n\n"
"<ul><li>w0 w1 w2 w3 w4 w5 w6 w7 w8 w9</li></ul>"  [wrap_list_items=true; bodywidth=15]
    -> "  * w0 w1 w2 w3\n    w4 w5 w6 w7\n    w8 w9\n\n"
"<ul><li>w0 w1 w2 w3 w4 w5 w6 w7 w8 w9</li></ul>"  [wrap_list_items=true, ul_item_mark="+"; bodywidth=15]
    -> "  + w0 w1 w2 w3 w4 w5 w6 w7 w8 w9\n\n"
"<ol><li>w0 w1 w2 w3 w4 w5 w6 w7 w8 w9</li></ol>"  [wrap_list_items=true; bodywidth=15]
    -> "  1. w0 w1 w2 w3 w4 w5 w6 w7 w8 w9\n\n"
"<p>w0 w1 w2 w3 w4 w5 w6 <a href=\"http://e.com/\">x</a></p>"  [bodywidth=15]
    -> "w0 w1 w2 w3 w4\nw5 w6\n[x](http://e.com/)\n\n"
"<p>w0 w1 w2 w3 w4 w5 w6 <a href=\"http://e.com/\">x</a></p>"  [wrap_links=false; bodywidth=15]
    -> "w0 w1 w2 w3 w4 w5 w6 [x](http://e.com/)\n\n"
"<p>a | b w0 w1 w2 w3 w4 w5</p>"  [bodywidth=15]
    -> "a | b w0 w1 w2 w3 w4 w5\n\n"
"<p>a | b w0 w1 w2 w3 w4 w5</p>"  [wrap_tables=true; bodywidth=15]
    -> "a | b w0 w1 w2\nw3 w4 w5\n\n"
"<p>-x w0 w1 w2 w3 w4 w5 w6</p>"  [bodywidth=15]
    -> "-x w0 w1 w2 w3 w4 w5 w6\n\n"
"<p>1. w0 w1 w2 w3 w4 w5 w6</p>"  [bodywidth=15]
    -> "1\\. w0 w1 w2 w3\nw4 w5 w6\n\n"
"<p>&nbsp;&nbsp;&nbsp;&nbsp;w0 w1 w2 w3 w4 w5</p>"  [bodywidth=15]
    -> "    w0 w1 w2 w3 w4 w5\n\n"
"<p>w0 w1 w2 w3 w4 w5 w6 <a href=\"http://e/\">x</a></p>"  [inline_links=false; bodywidth=15]
    -> "w0 w1 w2 w3 w4\nw5 w6 [x][1]\n\n   [1]:\nhttp://e/\n\n"
```

Direct `optwrap` calls with `body_width=10`: `'a\nb'` → `'a\n\nb\n\n'`; `'* a\n* b'` →
`'* a\n* b\n'`; `'a\n \nb'` → `'a\n\n\n\nb\n\n'`; `''` → `'\n'`; `' '` → `'\n\n'`;
`'\tx'` → `'\tx\n'`; `' \tx'` → `'        x\n\n'`; `'> '` → `'>\n'`.

## Entities and character references

**Named entities** (`&name;`, and the HTML5 forms that may omit the `;`, as the tokeniser
recognises them):
1. If `name` is a key of `config.UNIFIABLE` (case-sensitive) and `unicode_snob` is false,
   write the ASCII replacement. `nbsp` → space, `lrm`/`rlm` → nothing.
2. With `unicode_snob`, `nbsp` gives U+00A0, and the others give their real characters.
3. Otherwise, if the name is a known HTML5 entity (the `html.entities.html5` table, so
   `&AMP;`, `&Eacute;`, `&NotEqualTilde;` work), write its character(s).
4. Unknown names are written back literally as `&name;`, **with a `;` added** when the
   source had none (`a&b c` → `a&b; c`).
5. The tokeniser of CPython 3.13.3 decides what counts as an entity. Observed: `&copy b` →
   `(C) b`; `&eacute` at the very end → literal `&eacute`; `&ampx` and `&nbspb` → literal;
   `a&b` at the end of input → `ab` and `AT&T` → `ATT` (the `&` is lost); `a & b` and a lone
   `&` stay as they are.

**Character references** (`&#NNN;`, `&#xHH;`, `&#XHH;`; without `;` when followed by a
non-digit, e.g. `&#65x` → `Ax`):
1. 128–159 map through `control_character_replacements` (`&#128;` → `€`, `&#150;` →
   `–`). Unmapped ones (129, 141, 143, 144, 157) stay as C1 controls.
2. 0, surrogates (`&#xD800;`), values above U+10FFFF and huge numbers → U+FFFD.
3. If the resulting code point is in `utils.unifiable_n` and `unicode_snob` is false → the
   ASCII form (`&#233;` → `e`, `&#x2014;` → `--`, `&#150;` → `-`). 160 is not in that
   table: `&#160;` is U+00A0, which collapses as whitespace.
4. `&#;`, `&#x;`, and `&#65` at the end of input are written literally.

Decoded `<`, `>` and `&` are plain text (`&lt;b&gt;` → `<b>`, `&amp;lt;` → `&lt;`).
Entities in attribute values are decoded by the tokeniser (in `href`, `src`, `alt`, `title`).
`decode_errors` affects only the CLI (`02-cli.md`).

```text
"&copy; &eacute; &mdash; &rarr; &lsquo;x&rsquo; &middot;"
    -> "(C) e -- -> 'x' *\n\n"
"&copy; &eacute; &mdash; &rarr; &lsquo;x&rsquo; &middot;"  [unicode_snob=true]
    -> "© é — → ‘x’ ·\n\n"
"&hellip; &euro; &zwnj; &Eacute; &AMP; &notin;"
    -> "… € ‌ É & ∉\n\n"
"&bogus; a&b c &amp"
    -> "&bogus; a&b; c &amp\n\n"
"AT&T"
    -> "ATT\n\n"
"&#65; &#x41; &#233; &#x2014; &#128; &#150; &#0; &#1114112;"
    -> "A A e -- € - � �\n\n"
"&#233; &#x2014; &#150;"  [unicode_snob=true]
    -> "é — –\n\n"
"x&#129;y &#65x &#; &#65"
    -> "xy Ax &#; &#65\n\n"
"&lrm;x&rlm;"
    -> "x\n\n"
"&lrm;x&rlm;"  [unicode_snob=true]
    -> "‎x‏\n\n"
"a&nbsp;b"  [unicode_snob=true]
    -> "a b\n\n"
"&lt;script&gt; &amp;lt;"
    -> "<script> &lt;\n\n"
```
