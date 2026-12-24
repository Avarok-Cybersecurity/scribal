# 04 — Inline formatting

## Marks

| Tags | Written at start and end | Setting |
|---|---|---|
| `em`, `i`, `u` | `emphasis_mark` (default `_`) | dropped when `ignore_emphasis` |
| `strong`, `b` | `strong_mark` (default `**`) | dropped when `ignore_emphasis` |
| `del`, `s`, `strike` | `~~` | **not** affected by `ignore_emphasis`. In `google_doc` mode, line-through *styles* are handled separately (`05b`) |
| `code`, `tt`, `kbd` (outside `<pre>`) | `` ` `` | not affected by `ignore_emphasis`. Content is not escaped, and its backticks are not handled specially (`<code>`x`</code>` → ``` ``x`` ```) |
| `q` | `open_quote` / `close_quote` (default `"`) | nested `q` uses the same marks |
| `sup`, `sub` | nothing, or the literal tags `<sup>`…`</sup>` / `<sub>`…`</sub>` when `include_sup_sub` | |
| `abbr`, `acronym` | see §abbr | |

Unclosed marks stay open until the end of the document (`x<b>a` → `x**a`). A stray end tag
still writes its mark (`x</em>y` → `x_y`). Empty elements still write both marks
(`<b></b>` → `****`).

## Spacing around emphasis (em, strong, del)

The marks are spaced so that the Markdown still parses. These rules were inferred from many
runs. `golden.jsonl` tags `inline`, `em-before-char`, `em-after-char`, `b-before-char` and
`b-after-char` hold the full matrix.

1. **Opening em/i/u.** A space is written before the mark when the most recent *text data*
   (the last text written, from any earlier element or entity) ends in a character for
   which Python's `str.isalnum()` is true (`x<em>a</em>` → `x _a_`; `é`, `中`, `²` count).
   No space is added when the em is opened right after another em opening mark
   (`x<em><i>a</i></em>` → `x __a__`). The check uses data, not marks, so this can put a space
   at the start of a new paragraph (`<p>a</p><em>b</em>` → `a\n\n _b_`).
2. **Opening strong/b or del/s/strike.** A space is written before the mark only when the
   most recent text data ends with the first character of that mark (`*<b>a</b>` →
   `* **a**`, `~<del>a</del>` → `~ ~~a~~`, and with `strong_mark='__'`, `_<b>a</b>` →
   `_ __a__`).
3. **First text inside an emphasis.** The first text chunk after an em/strong/del opening is
   stripped of leading and trailing whitespace. A whitespace-only chunk becomes empty
   (`x<b> a </b>y` → `x**a** y`, `<b> </b>` → `****`). An entity or character reference in
   that first position is not stripped.
4. **The follow-up space.** That first chunk arms a one-shot flag. The *next* text chunk
   written anywhere (inside the same emphasis, after its end tag, or after other tags) gets
   one leading space, unless its first character is whitespace or one of `! ( ) . ? [ ] { }`.
   Any text chunk clears the flag, even whitespace-only chunks and chunks that got no space.
   An entity or character reference chunk is checked against its converted text. `&nbsp;`
   counts as non-space here: `x<b>a</b>&nbsp;y` → `x**a**  y`. Marks, quotes, link brackets
   and code backticks are not text chunks, and a link start or code element clears the flag
   without adding a space (`x<b>a</b><a href="http://e/">l</a>` → `x**a**[l](http://e/)`).
   Examples: `x<b>a</b>y` → `x**a** y`; `x<b>a</b>!` → `x**a**!`; `x<b>a</b>,` → `x**a** ,`;
   `x<em>a<span>b</span></em>y` → `x _a b_y`.
5. With `ignore_emphasis`, rules 1–4 do not apply to em/strong: no marks, no stripping and no
   extra spaces (`x<b> a </b>y` → `x a y`). `del` keeps its rules.

```text
"x<em>a</em>y"
    -> "x _a_ y\n\n"
"x <em> a </em> y"
    -> "x _a_ y\n\n"
"foo<em>bar</em>"
    -> "foo _bar_\n\n"
"x.<em>a</em>.y"
    -> "x._a_.y\n\n"
"a<b>b</b>c"
    -> "a**b** c\n\n"
"x <b>y</b>."
    -> "x **y**.\n\n"
"<b>a</b><b>b</b>"
    -> "**a****b**\n\n"
"<em>a</em><em>b</em>"
    -> "_a_ _b_\n\n"
"<b>a</b><em>b</em>"
    -> "**a** _b_\n\n"
"<em>a</em><b>b</b>"
    -> "_a_**b**\n\n"
"x<b><i>a</i></b>y"
    -> "x** _a_** y\n\n"
"x<em><b>b</b>a</em>y"
    -> "x _**b** a_y\n\n"
"x<em>a<i>b</i></em>y"
    -> "x _a _b__ y\n\n"
"x<b>a<span> </span></b>y"
    -> "x**a **y\n\n"
"x<b>&nbsp;a</b>y"
    -> "x**  a**y\n\n"
"x<b>a</b>&amp;y"
    -> "x**a** &y\n\n"
"<b>a</b>&#46;"
    -> "**a**.\n\n"
"x<b>a</b><q>q</q>"
    -> "x**a**\" q\"\n\n"
"x<b>a</b><sup>2</sup>"
    -> "x**a** 2\n\n"
"x<del>a</del>y"
    -> "x~~a~~ y\n\n"
"*<b>a</b>"
    -> "* **a**\n\n"
"_<em>x</em>"
    -> "__x_\n\n"
"<p>a</p><em>b</em>"
    -> "a\n\n _b_\n\n"
"x<em>a</em>y"  [emphasis_mark="*"]
    -> "x *a* y\n\n"
"x<b>a</b>y"  [strong_mark="__"]
    -> "x__a__ y\n\n"
"x<b> a </b>y"  [ignore_emphasis=true]
    -> "x a y\n\n"
"<em>a</em><b>b</b>"  [ignore_emphasis=true]
    -> "ab\n\n"
"<del>a</del> <code>c</code>"  [ignore_emphasis=true]
    -> "~~a~~ `c`\n\n"
"x<b>a<br>b</b>y"
    -> "x**a  \nb**y\n\n"
"<b>a<p>b</p>c</b>d"
    -> "**a\n\nb\n\nc**d\n\n"
```

## Inline code

`<code>`, `<tt>` and `<kbd>` outside `<pre>` write a backtick before and after the content.
Inside, text is not escaped (`<code>a*b_c</code>` → `` `a*b_c` ``), and whitespace collapses
as in normal text. Inside `<pre>`, these tags write nothing.

```text
"x<code>a b</code>y"
    -> "x`a b`y\n\n"
"<code>`x`</code>"
    -> "``x``\n\n"
"<code>  a  b  </code>"
    -> "` a b `\n\n"
"<code>&lt;div&gt; &amp;</code>"
    -> "`<div> &`\n\n"
"<code>a_b*c</code>"  [escape_snob=true]
    -> "`a_b*c`\n\n"
```

## `<q>`, `<sup>`, `<sub>`

```text
"x<q>y</q>z"
    -> "x\"y\"z\n\n"
"<q>a<q>b</q></q>"
    -> "\"a\"b\"\"\n\n"
"<q>hi</q>"  [open_quote="«", close_quote="»"]
    -> "«hi»\n\n"
"H<sub>2</sub>O and E=mc<sup>2</sup>"
    -> "H2O and E=mc2\n\n"
"H<sub>2</sub>O and E=mc<sup>2</sup>"  [include_sup_sub=true]
    -> "H<sub>2</sub>O and E=mc<sup>2</sup>\n\n"
```

## `<abbr>` / `<acronym>`

The element's text is written as usual. When it has a `title`, the pair (text, title) is
recorded. At the end of the document (in `finish()`, after the reference links), each
recorded abbreviation is written as `  *[TEXT]: TITLE` on its own line, in first-seen order,
with a blank line before the group. If the same text is recorded again, the later title
replaces the earlier one and keeps the original position. Without a title, nothing is
recorded.

```text
"<abbr title=\"HyperText\">HTML</abbr> and HTML again"
    -> "HTML and HTML again\n\n  *[HTML]: HyperText\n\n"
"<p><abbr title=\"T\">A</abbr></p><p>A b</p>"
    -> "A\n\nA b\n\n  *[A]: T\n\n"
"<abbr title=\"a\">X</abbr><abbr title=\"b\">Y</abbr>"
    -> "XY\n\n  *[X]: a\n  *[Y]: b\n\n"
"<abbr title=\"a\">X</abbr><abbr title=\"b\">X</abbr>"
    -> "XX\n\n  *[X]: b\n\n"
"<abbr>X</abbr>"
    -> "X\n\n"
"<acronym title=\"t\">X</acronym>"
    -> "X\n\n"
```

## Bullet and emphasis settings

`ul_item_mark`, `emphasis_mark` and `strong_mark` accept any string and are written
verbatim. The CLI's `-d` sets `ul_item_mark='-'`. `-e` sets `emphasis_mark='*'` and
`strong_mark='__'`. The wrapping pass looks at `ul_item_mark` too (`05-text.md`).

```text
"<ul><li>a<ul><li>b</li></ul></li></ul>"  [ul_item_mark="-"]
    -> "  - a\n    - b\n\n"
"<ul><li>a</li></ul>"  [ul_item_mark="+"]
    -> "  + a\n\n"
"x<em><i>a</i></em>"  [emphasis_mark="*"]
    -> "x **a**\n\n"
"*<em>a</em>"  [emphasis_mark="*"]
    -> "**a*\n\n"
```
