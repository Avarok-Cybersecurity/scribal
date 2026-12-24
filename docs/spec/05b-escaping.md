# 05b — Escaping, google_doc, non-content markup, malformed input

## Markdown escaping of text

Text data outside `<pre>` and `<code>` is passed through `utils.escape_md_section(chunk,
snob=escape_snob)` **per text chunk** (each run of text between tags), before whitespace
is collapsed. Entity and character-reference chunks are **not** escaped (`&#45; x` → `- x`).
Text inside `<pre>`, inline code, link URLs, image `src` and `alt` (which uses `escape_md`),
and the `bypass_tables`/`images_as_html` HTML output is not escaped this way. Link *text*
is ordinary text.

`escape_md_section` steps, in order:
1. A backslash followed by one of ``\ ` * _ { } [ ] ( ) # + - . !`` gets a second backslash
   (`\*` → `\\*`, `\a` stays as it is).
2. Only with `snob`: each of ``` ` * _ { } [ ] ( ) # ! ``` gets a backslash in front.
3. At the start of the chunk or right after a newline inside it (the chunk's own newlines,
   before collapsing), with optional leading whitespace:
   - digits followed by `.` and whitespace → backslash before the dot (`1. x` → `1\. x`);
   - `+` followed by whitespace → `\+`;
   - `-` followed by whitespace or another `-` → `\-` (`- x`, `--`, `---`, `-- x`).

Since the check runs per chunk and not per output line, a chunk that starts in mid-line is
escaped too (`x<span>- y</span>` → `x\- y`), and a source newline later collapsed to a space
still triggers it (`x\n- y` → `x \- y`). A number split across chunks is not escaped
(`<span>1</span>. x` → `1. x`). Characters not covered stay as they are: `*`, `_`, `#`,
`>`, `|`, `~`, backquote, `***`, `* x`, `# h`, `> q`, `1) x`. They may well change the
meaning of the Markdown. `--escape-all` (CLI) sets `escape_snob`.

```text
"1. x"
    -> "1\\. x\n\n"
"2023. year"
    -> "2023\\. year\n\n"
"- x"
    -> "\\- x\n\n"
"+ x"
    -> "\\+ x\n\n"
"* x"
    -> "* x\n\n"
"---"
    -> "\\---\n\n"
"<p>-</p><p>--</p><p>-x</p>"
    -> "-\n\n\\--\n\n-x\n\n"
"x<span>- y</span>"
    -> "x\\- y\n\n"
"x\n- y"
    -> "x \\- y\n\n"
"<span>1</span>. x"
    -> "1. x\n\n"
"&#45; x"
    -> "- x\n\n"
"<li>1. x</li>"
    -> "* 1\\. x\n\n"
"# h *a* _b_ `c` [d](e) > f | g"
    -> "# h *a* _b_ `c` [d](e) > f | g\n\n"
"# h *a* _b_ `c` [d](e) > f | g"  [escape_snob=true]
    -> "\\# h \\*a\\* \\_b\\_ \\`c\\` \\[d\\]\\(e\\) > f | g\n\n"
"a\\*b \\a"
    -> "a\\\\*b \\a\n\n"
"a\\*b \\a"  [escape_snob=true]
    -> "a\\\\\\*b \\a\n\n"
"<a href=\"http://e/a_b\">a_b</a>"  [escape_snob=true]
    -> "[a\\_b](http://e/a_b)\n\n"
"<img src=\"a_b.png\" alt=\"a_b [x]\">"  [escape_snob=true]
    -> "![a_b \\[x\\]](a_b.png)\n\n"
"<pre>1. x *y*</pre><code>*y*</code>"  [escape_snob=true]
    -> "\n    1. x *y*\n\n`*y*`\n\n"
```

## `google_doc=True`

For HTML exported by Google Docs. Behaviour that differs from the normal path:

- The content of `<style>` elements is collected and parsed with `dumb_css_parser`, which
  maps selectors to property dicts. Each element's style is `element_style(attrs, css,
  parent_style)` (`01b-utils.md`), so `class` and `style` attributes both count, and styles
  inherit from the enclosing element.
- **Inline emphasis from styles** (on any element): `font-weight` in
  `BOLD_TEXT_STYLE_VALUES` (`bold`, `700`, `800`, `900`) → strong mark. `font-style: italic`
  → emphasis mark. A `font-family` that is exactly `courier new` or `consolas` (case-
  insensitive, unquoted, no list) → backticks. `text-decoration: line-through` →
  nothing, or, with `hide_strikethrough`, the text is dropped. When several apply, the
  order outside to inside is italic, bold, code (`_**x**_`). Styled emphasis follows the
  same spacing rules as tags (`04-inline.md`), except that an empty or whitespace-only
  styled element writes only its opening mark (`<span style="font-weight:bold"> </span>x`
  → `** x`).
- **Paragraphs**: `<p>` and `<div>` separate with a hard line break (two spaces and a
  newline) and not a blank line. Headings still get blank lines.
- **Lists**: the list type comes from the CSS `list-style-type` on the `<ul>`/`<ol>`
  element itself (`disc`, `circle`, `square`, `none` → bullet; anything else or missing →
  numbered). This applies even to `<ul>` (an unstyled `<ul>` is numbered). Items are
  indented 2 spaces per level, where level = the list's `margin-left` (in `pt`) divided by
  `google_list_indent` (default 36). An unstyled list has level 0, so no indent. Lists are
  not separated by blank lines.
- Elements with a CSS `height` are treated as empty-paragraph spacers.
- `<b>`, `<em>` and the other emphasis tags keep working.
- Not pinned down: the exact interplay of nested styled spans with paragraph breaks. Such
  styles can produce a mark followed by a hard break inside the emphasis
  (`<p style="font-weight:bold">x</p>` → `**x  \n**`). See golden tag `gdoc` for the
  recorded cases.

```text
"<html><head><style>.b{font-weight:bold}.i{font-style:italic}.m{font-family:Courier New}.s{text-decoration:line-through}</style></head><body><p><span class=\"b\">B</span> <span class=\"i\">I</span> <span class=\"m\">M</span> <span class=\"s\">S</span></p></body></html>"  [google_doc=true]
    -> "**B**  _I_  `M` S\n\n"
"<span style=\"font-style:italic;font-weight:bold\">BI</span>"  [google_doc=true]
    -> "_**BI**_\n\n"
"<span style=\"font-family:Courier\">c</span><span style=\"font-family:Consolas\">d</span>"  [google_doc=true]
    -> "c`d`\n\n"
"<p><span style=\"text-decoration:line-through\">S</span>x</p>"  [google_doc=true, hide_strikethrough=true]
    -> "x\n\n"
"<p>a</p><p>b</p><div>c</div>"  [google_doc=true]
    -> "a  \nb  \nc\n\n"
"<h1>T</h1>x"  [google_doc=true]
    -> "# T\n\nx\n\n"
"<ul><li>a</li><li>b</li></ul>"  [google_doc=true]
    -> "1. a\n2. b\n\n"
"<ul style=\"list-style-type:disc\"><li>a</li></ul>"  [google_doc=true]
    -> "* a\n\n"
"<ul style=\"list-style-type:disc;margin-left:36pt\"><li>a</li></ul><ul style=\"list-style-type:disc;margin-left:72pt\"><li>b</li></ul>"  [google_doc=true]
    -> "  * a\n    * b\n\n"
"<ul style=\"margin-left:72pt\"><li>a</li></ul>"  [google_doc=true, google_list_indent=72]
    -> "  1. a\n\n"
"<p style=\"font-weight:bold\">x</p>"  [google_doc=true]
    -> "**x  \n**\n\n"
"<span style=\"font-weight:bold\"> </span>x"  [google_doc=true]
    -> "** x\n\n"
```

## Non-content markup

- Comments, `<!DOCTYPE>`, processing instructions (`<?xml ...?>`) and CDATA sections
  (`<![CDATA[x]]>`) write nothing. Their content is dropped.
- `<head>`, `<style>`, `<script>`: hidden, using the shared counter (`03-blocks.md`).
  `<title>` outside `<head>` is visible.
- Form controls: `<input>` writes nothing. `<textarea>`, `<select>`/`<option>`, `<button>`
  write their text content, and markup inside a textarea is parsed.
- `<svg>`, `<math>`, `<iframe>`, `<object>`, `<noscript>` and unknown elements write their
  text content.
- Tag and attribute names are case-insensitive. `<br/>`, `<hr/>` and `<p/>` count as start
  tags (`<p/>` opens a paragraph that is never closed).

```text
"x<!-- c -->y<!DOCTYPE html><?pi?><![CDATA[z]]>w"
    -> "xyw\n\n"
"a<script>if(a<b){}</script>b<style>p{}</style>c"
    -> "abc\n\n"
"<title>T</title>x"
    -> "Tx\n\n"
"<head><title>T</title></head>x"
    -> "x\n\n"
"<textarea><b>x</b></textarea><input value=\"v\"><select><option>a</option><option>b</option></select>"
    -> "**x** ab\n\n"
"<P>A</P><B>x</B><A HREF=\"http://e/\">l</A>"
    -> "A\n\n**x**[l](http://e/)\n\n"
"<br/>x<hr/>"
    -> "  \nx\n\n* * *\n\n"
```

## Malformed input

The tokeniser is Python's `html.parser.HTMLParser` (CPython 3.13.3 behaviour, with
`convert_charrefs=False`). Text that does not form a tag is written literally (`a<b`,
`a<`, `<>a`, `< p>a`). An incomplete tag at the end of input is held back by the tokeniser,
and `close()` then writes it as text. An unclosed `<script>`/`<style>` swallows the rest of
the input. End tags with no matching start tag are ignored, except for marks (`</em>` → `_`)
and the counter tags. No tree is built: misnested tags apply in the order they appear.

```text
"a<b"
    -> "a<b\n\n"
"a</b"
    -> "a</b\n\n"
"<>a"
    -> "<>a\n\n"
"< p>a"
    -> "< p>a\n\n"
"<p a=\"1>x"
    -> "<p a=\"1>x\n\n"
"<script>x</script"
    -> "\n"
"a<script>b"
    -> "a\n\n"
"<div>a</span>b</div>"
    -> "ab\n\n"
"<p>a<div>b</p>c</div>"
    -> "a\n\nb\n\nc\n\n"
"<b>a<i>b</b>c</i>"
    -> "**a _b** c_\n\n"
"x</em>y"
    -> "x_y\n\n"
"<ul><li>a<li>b</ul>c"
    -> "  * a\n  * b\nc\n\n"
```
