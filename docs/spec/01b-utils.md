# 01b — `html2text.utils` (public helper functions)

All signatures come from `inspect.signature`. All behaviour comes from calling the functions.
The module also re-exports `config`, `html` (stdlib module), and the typing names `Dict`,
`List`, `Optional`.

## Tables and constants

- `control_character_replacements: Dict[int, int]` has 27 entries. Each maps a C1 code point
  to the code point the HTML standard (WHATWG, "numeric character reference end state")
  substitutes for it: 128→8364, 130→8218, 131→402, 132→8222, 133→8230, 134→8224, 135→8225,
  136→710, 137→8240, 138→352, 139→8249, 140→338, 142→381, 145→8216, 146→8217, 147→8220,
  148→8221, 149→8226, 150→8211, 151→8212, 152→732, 153→8482, 154→353, 155→8250, 156→339,
  158→382, 159→376. (129, 141, 143, 144 and 157 are absent.)
- `unifiable_n: Dict[int, str]` has 37 entries: the code point of each `config.UNIFIABLE`
  entity mapped to its ASCII text. It leaves out `nbsp` (160): 169→`(C)`, 183→`*`,
  224–229→`a`, 230→`ae`, 232–235→`e`, 236–239→`i`, 242–246→`o`, 249–252→`u`, 339→`oe`,
  8206→`''`, 8207→`''`, 8211→`-`, 8212→`--`, 8216/8217→`'`, 8220/8221→`"`, 8592→`<-`,
  8594→`->`.

## Functions

**`hn(tag: str) -> int`**: heading level. Returns `n` when `tag` is exactly `h` followed by
one digit 1–9 (`'h1'`→1, `'h9'`→9). Returns 0 for anything else (`'h0'`, `'h10'`, `'h1x'`,
`'hr'`, `'hx'`, `'H1'`, `'h'`). `hn('')` raises `IndexError`. So `<h7>`–`<h9>` render as
7–9 `#` characters.

**`dumb_property_dict(style: str) -> Dict[str, str]`**: parses a CSS declaration list. Splits
on `;`. Each piece must contain `:`. It is split at the first `:`, and both key and value are
stripped and **lower-cased**. Pieces without `:` are ignored. Examples: `'a : b ; c:d'` →
`{'a': 'b', 'c': 'd'}`; `'A:B'` → `{'a': 'b'}`; `'a:b:c'` → `{'a': 'b:c'}`;
`'font-family: "Courier New"'` → `{'font-family': '"courier new"'}` (the quotes stay).

**`dumb_css_parser(data: str) -> Dict[str, Dict[str, str]]`**: parses a style sheet.
`@import ...;` statements are removed. The rest is split on `}`. Each non-empty piece is split
on `{` into a selector (stripped, case kept) and declarations (`dumb_property_dict`). A later
rule with the same selector **replaces** the earlier one (`'.x{a:b}.x{c:d}'` →
`{'.x': {'c': 'd'}}`). Comments are not removed (`'/*c*/.x{a:b}'` → key `'/*c*/.x'`).
Trailing junk with no `{` is ignored. When a piece contains more than one `{` (for example
nested `@media p{.y{c:d}}`), the whole result is `{}`. `'x'` → `{}`; `'{a:b}'` →
`{'': {'a': 'b'}}`.

**`element_style(attrs, style_def, parent_style) -> Dict[str, str]`**: starts with a copy of
`parent_style`. Then, for each class name in `attrs['class'].split()` in order, it merges
`style_def['.' + name]` when present. Then it merges `dumb_property_dict(attrs['style'])`.
Later merges win. A `class` or `style` key whose value is `None` raises `AssertionError`. Empty strings are
fine.

**`google_list_style(style) -> str`**: returns `'ul'` when `style['list-style-type']` is one
of `disc`, `circle`, `square`, `none`. Otherwise (including missing, `decimal`,
`lower-alpha`) it returns `'ol'`.

**`google_has_height(style) -> bool`**: `True` when the key `'height'` is present (any value,
even `''`).

**`google_text_emphasis(style) -> List[str]`**: collects, in this order, the
`text-decoration` value, the `font-style` value and the `font-weight` value, for those keys
present. Values are not filtered (`{'font-weight': '600'}` → `['600']`).

**`google_fixed_width_font(style) -> bool`**: `True` only when `style['font-family']` is
exactly `'courier new'` or `'consolas'`. Values are lower-cased by the CSS helpers, but
quoted values such as `'"courier new"'` and font lists do not match.

**`list_numbering_start(attrs) -> int`**: returns `int(attrs['start']) - 1` when `start` is
present and parses as an int (Python `int()` rules, so `' 3 '`→2, `'+4'`→3, `'-3'`→-4).
Returns `0` when it is absent or not an integer (`'x'`, `'1.5'`, `''`). `start=None` raises
`AssertionError`.

**`skipwrap(para: str, wrap_links: bool, wrap_list_items: bool, wrap_tables: bool) -> bool`**:
`True` when the wrapping pass must leave the line alone. Rules are in `05-text.md` §Wrapping.

**`escape_md(text: str) -> str`**: puts a backslash before each of `\ [ ] ( )`
(`RE_MD_CHARS_MATCHER`). `'a\\b[c](d)*_'` → `'a\\\\b\\[c\\]\\(d\\)*_'`.

**`escape_md_section(text: str, snob: bool = False) -> str`**: escaping for running text. The
steps are listed in `05b-escaping.md`.

**`reformat_table(lines: List[str], right_margin: int) -> List[str]`**: pads one pipe table.
Observed algorithm:
1. Split every line on `|` into cells.
2. The width of column *i* is the largest `len(cell.rstrip())` over all lines that have a
   column *i*, plus `right_margin`. Widths count code points, not display columns, so CJK
   is not double-width.
3. A line made only of `-` and `|` characters, with at least one `|`, is a separator. It is
   rendered as `'|' + '-'*(W0+1) + '|' + '-'*W1 + '|' + ...` over its own cells.
4. Every other line is rendered as `'| ' + cell0.ljust(W0) + '|' + cell1.ljust(W1) + '|' ...`
   over the cells it has. Cells keep their leading space (the raw table writes `"| "`
   between cells). A single-column `---` line has no `|`, so it is an ordinary cell:
   `'| --- |'`.
5. `[]` raises `IndexError`.

```text
reformat_table(['a| bb','---|---','ccc| d'], 1) -> ['| a   | bb |', '|-----|----|', '| ccc | d  |']
reformat_table(['a| bb','---|---','ccc| d'], 0) -> ['| a  | bb|', '|----|---|', '| ccc| d |']
reformat_table(['a','---','ccc'], 1)            -> ['| a   |', '| --- |', '| ccc |']
reformat_table(['x| y'], 1)                     -> ['| x | y |']
reformat_table(['|'], 1)                        -> ['|  | |']
reformat_table(['a| b',':---|---:'], 1)         -> ['| a    | b   |', '| :--- |---: |']
reformat_table(['a| b','---|---','c| d| e| f'], 1) -> ['| a   | b  |', '|-----|----|', '| c   | d  | e | f |']
```

**`pad_tables_in_text(text: str, right_margin: int = 1) -> str`**: splits `text` on `\n`. A
line that *contains* `config.TABLE_MARKER_FOR_PAD` (`special_marker_for_table_padding`) is
dropped and toggles "in table". Lines inside a table are collected. At the closing marker
they are replaced by `reformat_table(collected, right_margin)` followed by one empty line.
Lines outside tables pass through. A table that is never closed is **dropped**, together
with its lines. Two markers with nothing between them raise `IndexError`. The result is
joined with `\n`.

```text
pad_tables_in_text('before\nM\na| b\n---|---\nc| d\nM\nafter')  (M = the marker)
    -> 'before\n| a   | b  |\n|-----|----|\n| c   | d  |\n\nafter'
pad_tables_in_text('M\na| b\n')  -> ''
pad_tables_in_text('x')          -> 'x'
```

During `handle()` with `pad_tables=True`, the raw text marks each table with the lines
`<special_marker_for_table_padding>  ` and `</special_marker_for_table_padding>  `. These
lines end in two spaces, so `optwrap` keeps them, and `pad_tables_in_text` removes them
afterwards (`03b-tables.md`).
