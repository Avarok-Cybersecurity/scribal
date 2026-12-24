# 03b — Tables, definition lists, `single_line_break`

## Tables (default mode)

Default rendering is a loose pipe table written straight into the text flow:

- `<table>` requests **no** paragraph break. Text right before the table runs into the first
  cell (`x<table><tr><td>a</td></tr></table>` → `xa  \n---`).
- Each cell after the first in a row begins with `| `. Whitespace at the very start of a row
  is dropped. Other cell whitespace collapses as in normal text, so `<td> a </td><td> b </td>`
  gives `a |  b `.
- `</tr>` requests a Markdown hard break (`"  "` + newline).
- After the **first** row, a separator line follows: one `---` per cell of the first row,
  joined with `|`. Later rows with more or fewer cells are written as they are.
- `<th>` and `<td>` behave the same. `colspan`, `align` and other attributes are ignored.
  `<caption>` text runs into the first cell. `thead`/`tbody`/`tfoot` are transparent.
- `<p>` inside a row is ignored. `<br>` inside a cell is a hard break that splits the row
  across lines. Lists inside cells are written as lists, which breaks the table.
- A hard break still pending at the end of the document is dropped, so the last line has no
  trailing spaces. If text follows the table, the break is written (`---  \n  \nq`).
- The table is not marked off for wrapping: a long first cell is wrapped as a normal
  paragraph unless the line contains ` | `. A line with ` | ` (space, bar, space) is wrapped
  only when `wrap_tables` is set (`05-text.md`). The default writer puts no space before the
  bar, so most rows contain `| ` but not ` | `.

```text
"<table><tr><th>H1</th><th>H2</th></tr><tr><td>a</td><td>b</td></tr></table>"
    -> "H1| H2  \n---|---  \na| b\n\n"
"<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>"  [bodywidth=0]
    -> "a| b  \n---|---  \nc| d\n"
"<table><tr><td>a</td><td>b</td></tr><tr><td>c</td><td>d</td></tr></table>z"  [bodywidth=0]
    -> "a| b  \n---|---  \nc| d  \nz\n"
"<table><tr><td>a</td></tr></table>"
    -> "a  \n---\n\n"
"x<table><tr><td>a</td><td>b</td></tr></table>y"
    -> "xa| b  \n---|---  \ny\n\n"
"<p>p</p><table><tr><td>a</td></tr></table><p>q</p>"
    -> "p\n\na  \n---  \n  \nq\n\n"
"<table><tr><td>a</td><td>b</td><td>c</td></tr><tr><td>d</td></tr></table>"
    -> "a| b| c  \n---|---|---  \nd\n\n"
"<table><tr><td><p>a</p><p>b</p></td><td>c</td></tr></table>"
    -> "ab| c  \n---|---\n\n"
"<table><tr><td>a<br>b</td><td>c</td></tr></table>"
    -> "a  \nb| c  \n---|---\n\n"
"<table><tr><td> a </td><td> b </td></tr></table>"  [bodywidth=0]
    -> "a |  b   \n---|---\n"
"<table><caption>Cap</caption><tr><td>a</td></tr></table>"
    -> "Capa  \n---\n\n"
"<table><tr><td><ul><li>x</li></ul></td></tr></table>"
    -> "  * x\n\n  \n---\n\n"
"<table></table>"
    -> "\n\n"
"<td>a</td><td>b</td>"
    -> "a| b\n\n"
```

## `pad_tables=True`

The raw text wraps each table in marker lines, `<special_marker_for_table_padding>  ` before
it and `</special_marker_for_table_padding>  ` after it. Each marker line also takes any text
already sitting on that line, such as the `x` in `x<table>`. After wrapping,
`pad_tables_in_text` replaces each marked region with aligned rows and one blank line, and
drops the marker lines **together with any text on them** (`01b-utils.md`). Consequences
seen in the output:

- Text glued to the table start is lost: `x<table><tr><td>a</td></tr></table>y` →
  `"| a   |\n| --- |\n\ny\n\n"`.
- A document ending with a padded table ends in `\n\n\n`.
- An unclosed `<table>` makes the whole table disappear (`<table><tr><td>a</td><td>b</td>`
  → `""`, an empty string).
- A nested table raises `IndexError` from `handle()`.
- `pad_tables` applies only to the default mode. `bypass_tables` and `ignore_tables` turn
  the markers off.

```text
"<table><tr><th>H1</th><th>H2</th></tr><tr><td>a</td><td>b</td></tr></table>"  [pad_tables=true]
    -> "| H1  | H2 |\n|-----|----|\n| a   | b  |\n\n\n"
"<table><thead><tr><th>H</th></tr></thead><tbody><tr><td>longer cell</td></tr></tbody></table>"  [pad_tables=true]
    -> "| H           |\n| ---         |\n| longer cell |\n\n\n"
"<table><tr><td>a</td></tr><tr><td>b</td><td>c</td><td>ddd</td></tr></table>"  [pad_tables=true]
    -> "| a   |\n| --- |\n| b   | c | ddd |\n\n\n"
"<table><tr><td>é</td><td>中文</td></tr><tr><td>abc</td><td>d</td></tr></table>"  [pad_tables=true]
    -> "| é   | 中文 |\n|-----|----|\n| abc | d  |\n\n\n"
"<table></table>"  [pad_tables=true]
    -> "|  |\n\n\n"
"<table><tr><td>a</td><td>b</td>"  [pad_tables=true]
    -> ""
"<table><tr><td>a<table><tr><td>in</td></tr></table></td></tr></table>"  [pad_tables=true]
    -> raises IndexError
"<table><tr><td>1</td><td>2</td></tr></table><table><tr><td>3</td></tr></table>"  [pad_tables=true]
    -> "| 1   | 2  |\n|-----|----|\n\n| 3   |\n| --- |\n\n\n"
```

## `bypass_tables=True`

Table tags are written as bare HTML tags with **no attributes**: `<table>`, `<tr>`, `<td>`,
`<th>`. Each start tag is followed by a hard break, and cell contents are rendered as
Markdown paragraphs. The end tags `</td>`, `</th>`, `</tr>` and `</table>` are written
inline. Text before the table gets a hard break.

```text
"<table><tr><td>a</td></tr></table>"  [bypass_tables=true]
    -> "<table>  \n<tr>  \n<td>\n\na\n\n</td></tr></table>\n\n"
"<table><tr><td>a</td></tr></table>"  [bypass_tables=true; bodywidth=0]
    -> "<table>  \n<tr>  \n<td>\n\na\n</td></tr></table>\n"
"x<table border=\"1\"><tr><td colspan=\"2\">a</td></tr></table>y"  [bypass_tables=true]
    -> "x  \n<table>  \n<tr>  \n<td>\n\na\n\n</td></tr></table>y\n\n"
"<table><tr><td><b>a</b></td><td><a href=\"http://e/\">l</a></td></tr></table>"  [bypass_tables=true]
    -> "<table>  \n<tr>  \n<td>\n\n**a**\n\n</td>  \n<td>\n\n[l](http://e/)\n\n</td></tr></table>\n\n"
```

## `ignore_tables=True`

Table tags write nothing, with one exception: `</tr>` still writes a hard break. So each row
becomes one line with its cell texts run together, and the table is not separated from the
text around it. `<p>` inside cells works as usual (it is ignored only in default table mode). `ignore_tables` wins over `bypass_tables` and `pad_tables`.

```text
"<table><tr><th>H1</th><th>H2</th></tr><tr><td>a</td><td>b</td></tr></table>"  [ignore_tables=true]
    -> "H1H2  \nab\n\n"
"x<table><tr><td>a</td></tr></table>y"  [ignore_tables=true]
    -> "xa  \ny\n\n"
"<table><tr><td><p>a</p><p>b</p></td><td>c</td></tr></table>"  [ignore_tables=true]
    -> "a\n\nb\n\nc\n\n"
"<table><tr><td>a</td></tr></table>"  [ignore_tables=true, bypass_tables=true]
    -> "a\n\n"
```

## Definition lists

`<dl>` requests a paragraph break. `<dt>` ends with a single newline. `<dd>` starts with
4 spaces of indent and ends with a newline. The wrapping pass then sees the `dt` line as
plain text, followed by a blank line, and leaves the `dd` lines alone (they start with
4 spaces).

```text
"<dl><dt>t</dt><dd>d</dd></dl>"
    -> "t\n\n    d\n\n"
"<dl><dt>t</dt><dd>d1</dd><dd>d2</dd><dt>t2</dt><dd>e</dd></dl>"
    -> "t\n\n    d1\n    d2\nt2\n\n    e\n\n"
"<dl><dt>t</dt><dd>d</dd></dl>"  [bodywidth=0]
    -> "t\n    d\n"
```

## `single_line_break`

When `single_line_break` is true, paragraph breaks become single newlines in the raw text.
List ends are not affected. With a non-zero `body_width`, the wrapping pass puts the blank
lines back, so the setting is visible only with `body_width=0` (the CLI help says so).

```text
"<p>a</p><p>b</p>"  [single_line_break=true]
    -> "a\n\nb\n\n"
"<p>a</p><p>b</p>"  [single_line_break=true; bodywidth=0]
    -> "a\nb\n"
"<h1>a</h1>b"  [single_line_break=true; bodywidth=0]
    -> "# a\nb\n"
"<ul><li>a</li></ul>b"  [single_line_break=true; bodywidth=0]
    -> "  * a\n\nb\n"
"<pre>a</pre>b"  [single_line_break=true; bodywidth=0]
    -> "\n    a\nb\n"
```
