# 03 — Block elements and blank lines

Outputs below are `handle()` results. Where the raw text matters, an example with
`bodywidth=0` shows it: with width 0, `handle()` returns the raw text exactly. The default
output is that raw text after the wrapping pass, which also normalises blank lines
(`05-text.md` §Wrapping). For an exact match, implement both stages.

## Tag classes

Each tag, placed between `x` and `z` as `x<t>y</t>z` with `bodywidth=0`, gives:

| Result | Tags |
|---|---|
| no effect, contents inline (`xyz`) | `span`, `section`, `article`, `header`, `footer`, `nav`, `main`, `aside`, `center`, `address`, `figure`, `figcaption`, `details`, `summary`, `fieldset`, `legend`, `form`, `label`, `button`, `option`, `body`, `html`, `title`*, `table`/`td`/`th`/`caption`/`tbody`/`thead`/`tfoot`/`col`/`colgroup` (outside table mode, `03b`), `noscript`, `template`, `canvas`, `video`, `audio`, `source`, `picture`, `img` (without `src`), `a` (without `href`), `abbr`, `sup`, `sub`, `font`, `small`, `mark`, `cite`, `dfn`, `var`, `samp`, `ins`, `big`, any unknown or custom tag |
| paragraph block | `p`, `div` → `x\n\ny\n\nz`; `h1`..`h9` → `x\n\n# y\n\nz`; `blockquote` → `x\n\n> y\n\nz`; `pre` → `x\n    \n    \n    y\n\nz`; `hr` → `x\n\n* * *\n\nyz` |
| hidden (counter, see below) | `head`, `style`, `script` → `xz` |
| other | `dl` → `x\n\nyz`; `dt` → `xy\nz`; `dd` → `x    y\nz`; `li` → `x\n* y\nz`; `ul`/`ol` → `x\n\ny\nz`; `tr` → `xy  \nz`; `br` → `x  \nyz`; inline marks (`04-inline.md`) |

\* `<title>` alone is not hidden. It is hidden inside `<head>`.

**Hidden content.** `head`, `style` and `script` share one counter. A start tag adds 1, an
end tag subtracts 1, and text is written only while the counter is 0. A stray end tag
therefore pushes it to −1, hiding *everything after it*, until a matching start tag brings it
back to 0. The content of that later element then becomes visible. Examples: `a</script>b` →
`a`; `a</style>b<style>x</style>c` → `ax`; `a</head>b<head>c</head>d` → `ac`. Because of
the tokeniser, the content of `script`/`style` is raw text: markup inside it is not parsed.

## Paragraph breaks: the model

The renderer keeps a *pending break* in place of writing newlines at once:

- A paragraph-level start or end tag requests a **paragraph break** (two newlines). Repeated
  requests do not add up. `<p></p><p></p>x` → `x`.
- At the very start of the document, pending breaks are thrown away: no leading blank lines.
  `<pre>` is the exception (see below).
- The pending break is written just before the next visible text. Inside blockquotes, each
  newline in it is followed by the quote prefix.
- `finish()` throws away a break that is still pending, then appends one `\n`. Lists are the
  exception: their end adds explicit newlines, which is why raw text after a list has
  3 or 4 newlines.
- The wrapping pass then collapses any run of blank lines to one (`05-text.md`). So in
  default output, blocks are separated by exactly one blank line, and the document ends in
  `\n\n`.

```text
""
    -> "\n\n"
"a"
    -> "a\n\n"
"<p>a</p><p>b</p>"
    -> "a\n\nb\n\n"
"<p>a</p><p>b</p>"  [bodywidth=0]
    -> "a\n\nb\n"
"a<p>b</p>c"
    -> "a\n\nb\n\nc\n\n"
"<p></p><p></p>x"  [bodywidth=0]
    -> "x\n"
"<div><div>a</div></div>"
    -> "a\n\n"
"<div> </div>"
    -> "\n\n"
```

## Headings

`<hN>` for N = 1..9 writes N `#` characters, a space, then the content, as a paragraph
block. Whitespace right after the opening tag is kept as one space (`#  spaced title`).
`<br>` inside a heading is a hard break, and later lines get no `#`. Wrapped heading lines
are not re-prefixed. Inline marks work inside headings.

```text
"<h1>T</h1>"
    -> "# T\n\n"
"<h6>T</h6>"
    -> "###### T\n\n"
"<h7>T</h7>"
    -> "####### T\n\n"
"<h1> spaced  title </h1>"
    -> "#  spaced title\n\n"
"<h1>a<br>b</h1>"
    -> "# a  \nb\n\n"
"<h2><em>e</em> x</h2>"
    -> "## _e_ x\n\n"
"<h1></h1>"
    -> "#\n\n"
"x<h1>T</h1>y"
    -> "x\n\n# T\n\ny\n\n"
```

## Blockquotes

Each `<blockquote>` raises the quote depth and is a paragraph block. Every output line
inside it starts with the quote prefix. Directly nested starts write `> ` once per level
(`> > > x`). A line that starts after a newline inside depth *d* gets `>`×*d* followed by a
space. Blank separator lines inside a quote are `>` or `> ` in the raw text. Wrapping keeps
`> ` on continuation lines (`05-text.md`).

```text
"<blockquote>q</blockquote>"
    -> "> q\n\n"
"<blockquote><p>a</p><p>b</p></blockquote>"
    -> "> a\n>\n> b\n\n"
"<blockquote><p>a</p><p>b</p></blockquote>"  [bodywidth=0]
    -> "> a\n> \n> b\n"
"<blockquote>a<blockquote>b</blockquote>c</blockquote>"
    -> "> a\n>\n\n>> b\n\n>\n> c\n\n"
"<blockquote>a<blockquote>b</blockquote>c</blockquote>"  [bodywidth=0]
    -> "> a\n>\n>> b\n> \n> c\n"
"<blockquote><blockquote><blockquote>x</blockquote></blockquote></blockquote>"
    -> "> > > x\n\n"
"<blockquote>a<br><br>b</blockquote>"  [bodywidth=0]
    -> "> a  \n>   \n> b\n"
"<blockquote><ul><li>a</li><li>b</li></ul></blockquote>"  [bodywidth=0]
    -> ">   * a\n>   * b\n> \n\n"
"<blockquote><pre>a\nb</pre></blockquote>"  [bodywidth=0]
    -> "> \n>     a\n>     b\n"
"<blockquote>a</blockquote><blockquote>b</blockquote>"
    -> "> a\n\n> b\n\n"
```

## Lists

- `<ul>`/`<ol>` start a paragraph block and push a list level. `<li>` starts a new line
  (a single newline, not a paragraph break), then writes the indent and the marker.
- Indent: two spaces, plus, for each *enclosing* list level, 2 spaces when that level is a
  `ul` or 3 when it is an `ol`. The 3 does not depend on the number width.
- Markers: `ul` → `ul_item_mark` (default `*`) and a space. `ol` → the number, `.` and a
  space. Numbering starts at `start` (any Python int, negatives and zero included; invalid
  or missing → 1) and goes up by 1 per `<li>`.
- An `<li>` outside any list writes `* ` with no indent. An unclosed `<li>` is closed by the
  next `<li>`.
- Text inside an item continues on the marker line. Block children (`p`, `div`, `h*`,
  `blockquote`, `pre`) inside an item start new paragraphs **with no item indentation**. A
  `<pre>` inside an item is the exception: it is indented by the item marker width plus 4.
- An empty `<li></li>` writes its marker, and the next marker follows on the same line.
- After the outermost list closes, a paragraph break follows.

```text
"<ul><li>a</li><li>b</li></ul>"
    -> "  * a\n  * b\n\n"
"<ol><li>a</li><li>b</li></ol>"
    -> "  1. a\n  2. b\n\n"
"<ol start=\"5\"><li>a</li><li>b</li></ol>"
    -> "  5. a\n  6. b\n\n"
"<ol start=\"-2\"><li>a</li><li>b</li></ol>"
    -> "  -2. a\n  -1. b\n\n"
"<ol start=\"x\"><li>a</li></ol>"
    -> "  1. a\n\n"
"<ul><li>a<ul><li>b<ul><li>c</li></ul></li></ul></li></ul>"
    -> "  * a\n    * b\n      * c\n\n"
"<ol><li>a<ol><li>b</li></ol></li></ol>"
    -> "  1. a\n     1. b\n\n"
"<ol><li>a<ul><li>b<ol><li>c</li></ol></li></ul></li></ol>"
    -> "  1. a\n     * b\n       1. c\n\n"
"<ol start=\"98\"><li>a</li><li>b</li><li>c<ul><li>d</li></ul></li></ol>"
    -> "  98. a\n  99. b\n  100. c\n     * d\n\n"
"<ul><li><p>a</p></li><li><p>b</p></li></ul>"
    -> "  * a\n\n  * b\n\n"
"<ul><li>a<p>b</p></li></ul>"
    -> "  * a\n\nb\n\n"
"<ul><li>a<br>b</li></ul>"
    -> "  * a  \nb\n\n"
"<ul><li>a<pre>c</pre></li></ul>"
    -> "  * a\n        \n        c\n\n"
"<ol><li>a<pre>c\nd</pre></li></ol>"
    -> "  1. a\n         \n         c\n         d\n\n"
"<ul><li>a</li><li></li><li>c</li></ul>"
    -> "  * a\n  *   * c\n\n"
"<li>orphan</li>"
    -> "* orphan\n\n"
"<ul><li>a</li></ul><ul><li>b</li></ul>"
    -> "  * a\n\n  * b\n\n"
"<ul><li>a</li></ul>"  [bodywidth=0]
    -> "  * a\n\n\n"
"<ul><li>a</li><li>b</li></ul><p>c</p>"  [bodywidth=0]
    -> "  * a\n  * b\n\n\n\nc\n"
"<ul><li>a</li></ul>"  [ul_item_mark="-"]
    -> "  - a\n\n"
```

Lines that begin with list markers are not wrapped unless `wrap_list_items` is set. Even
then, only top-level `ul` items are wrapped (`05-text.md`).

## Preformatted text and code blocks

- `<pre>` is a paragraph block. Its text keeps all whitespace and newlines, including `\r`
  and tabs. Every line is indented by 4 spaces, plus the item indent inside lists. Inline
  marks still work inside `<pre>` (`**a**`, links), but Markdown escaping is not applied.
- The first newline right after `<pre>` is dropped, as HTML specifies.
- A pending paragraph break before `<pre>` is written as indented empty lines
  (`a<pre>b</pre>` → `a\n    \n    \n    b`). At document start, `<pre>` writes a leading
  `\n`.
- `<code>` inside `<pre>` writes no backticks.
- `mark_code=True` adds a `[code]` line before the block and a `[/code]` line after it.
- `backquote_code_style=True` writes a fenced block: a line of three backticks, then the
  unindented text, then three backticks. With both settings, the fence sits inside the
  `[code]` markers.

```text
"<pre>code\n  indented\n</pre>"
    -> "\n    code\n      indented\n    \n\n"
"<pre>\nx</pre>"
    -> "\n    x\n\n"
"a<pre>b</pre>c"
    -> "a\n\n    \n    \n    b\n\nc\n\n"
"<pre><b>a</b> <a href=\"http://x/\">l</a> <em>e</em></pre>"
    -> "\n    **a** [l](http://x/) _e_\n\n"
"<pre>a<p>b</p>c</pre>"  [bodywidth=0]
    -> "\n    a\n    \n    b\n    \n    c\n"
"<pre>x\ny</pre>"  [mark_code=true]
    -> "\n[code]\n\n    x\n    y\n[/code]\n\n"
"<pre>x\ny</pre>"  [backquote_code_style=true]
    -> "\n```\nx\ny\n```\n\n"
"<pre><code>x\ny</code></pre>"  [backquote_code_style=true, mark_code=true]
    -> "\n[code]\n\n```\nx\ny\n```\n\n[/code]\n\n"
"<pre></pre>"
    -> "\n\n"
```

## Horizontal rules and line breaks

`<hr>` is a paragraph block containing `* * *`. `<br>` writes a Markdown hard break: two
spaces, then a newline. Consecutive `<br>`s write lines of two spaces each.

```text
"a<hr>b"
    -> "a\n\n* * *\n\nb\n\n"
"<hr><hr>"
    -> "* * *\n\n* * *\n\n"
"a<br>b"
    -> "a  \nb\n\n"
"a<br><br>b"
    -> "a  \n  \nb\n\n"
"<br>"
    -> "  \n\n"
"a <br> b"
    -> "a  \nb\n\n"
```

Definition lists and `single_line_break` are covered in `03b-tables.md`.
