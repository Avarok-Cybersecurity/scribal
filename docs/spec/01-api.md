# 01 — Python API

## Module `html2text`: public names

`dir(html2text)` shows these non-dunder names. A drop-in replacement should export all of them.

| Name | What it is |
|---|---|
| `html2text(html, baseurl='', bodywidth=None) -> str` | convenience function (`00-overview.md`) |
| `HTML2Text` | the converter class (below) |
| `config`, `utils`, `elements` | submodules |
| `AnchorElement`, `ListElement` | re-exported from `elements` |
| `OutCallback` | re-exported from `_typing` |
| `control_character_replacements`, `dumb_css_parser`, `element_style`, `escape_md`, `escape_md_section`, `google_fixed_width_font`, `google_has_height`, `google_list_style`, `google_text_emphasis`, `hn`, `list_numbering_start`, `pad_tables_in_text`, `skipwrap`, `unifiable_n` | re-exported from `utils` (`01b-utils.md`) |
| `wrap` | the standard library's `textwrap.wrap` itself (`html2text.wrap is textwrap.wrap`) |
| `urlparse` | the module `urllib.parse` (not the function) |
| `html`, `re`, `string` | the standard-library modules of those names |
| `Dict`, `List`, `Optional`, `Tuple`, `Union` | `typing` aliases |
| `_typing`, `_version` | private submodules (see overview) |

`html2text.__doc__ == "html2text: Turn HTML into equivalent Markdown-structured text."`.

## `class HTML2Text(html.parser.HTMLParser)`

`HTML2Text(out: Optional[OutCallback] = None, baseurl: str = '', bodywidth: int = 78)`

- `bodywidth` is stored as `body_width`. `HTML2Text(bodywidth=None)` stores `None`, which
  disables wrapping, just as `0` does.
- `baseurl` is stored as `baseurl`.
- `out`: when given, every raw output piece is passed to `out(piece)` and not collected.
  `finish()` then returns `""`, and `handle()` returns `optwrap("")`, which is `"\n"` when
  wrapping is on. Joining the pieces gives exactly the raw text that `finish()` would
  otherwise return. Example: `handle('<p>a</p><p>b</p>')` calls `out` with
  `'a'`, `'\n\n'`, `'b'`, `'\n'`, `''`. When `out` is `None`, the attribute `out` holds a
  bound method `outtextf`.
- Each setting below starts at its default (most come from `config`) and can be changed
  any time before `handle()`/`feed()`.

### Methods

| Method | Behaviour |
|---|---|
| `handle(data: str) -> str` | Feeds `data`, takes the raw text from `finish()`, applies `optwrap()`, then `pad_tables_in_text()` if `pad_tables`. Returns the result. See "Reuse" below. |
| `feed(data: str) -> None` | Incremental input, passed to the tokeniser. Chunk boundaries may fall anywhere, even inside a tag (`feed('<scr'); feed('ipt>x</scr'); feed('ipt>after')` gives the same as one call). |
| `finish() -> str` | Closes the parser and flushes pending output: the trailing newline, pending reference links and abbreviation definitions. Returns the raw (unwrapped) text joined from the collected pieces. Calling it on a fresh instance returns `"\n"`. |
| `close() -> None` | The stdlib `HTMLParser.close` (docstring `"Handle any buffered data."`). It returns `None`. Use `finish()` to get text. |
| `optwrap(text: str) -> str` | The wrapping pass (`05-text.md` §Wrapping). Uses the instance's `body_width`, `wrap_links`, `wrap_list_items`, `wrap_tables` and `ul_item_mark`. |
| `outtextf(s: str) -> None` | Default `out`: appends `s` to the internal piece list. |
| `o(data: str, puredata: bool = False, force: Union[bool, str] = False) -> None` | Low-level emit used during rendering. Calling `self.o(text)` from a `tag_callback` inserts `text` at the current output position (see `tag_callback`). |
| `p()`, `pbr()`, `soft_br()` | Break requests for `tag_callback` code. Observed: when a callback that handles `<x>` calls `p()` or `pbr()`, `a<x>b<x>c` becomes `'a\n\nb\n\nc\n\n'`. With `soft_br()` it becomes `'a  \nb  \nc\n\n'` (a Markdown hard break). |
| `handle_starttag`, `handle_endtag`, `handle_startendtag`, `handle_data`, `handle_charref`, `handle_entityref`, `handle_comment`, `handle_decl`, `handle_pi`, `handle_tag(tag, attrs, start)`, `handle_emphasis(start, tag_style, parent_style)`, `charref(name) -> str`, `entityref(c) -> str`, `google_nest_count(style) -> int`, `previousIndex(attrs) -> Optional[int]` | Visible in `dir()`. These are the parser event handlers and rendering helpers. Only their observable effect (the output) is specified. With default settings, `charref('233')` returns `'e'`, `charref('x41')` returns `'A'`, `entityref('copy')` returns `'(C)'` and `entityref('bogus')` returns `'&bogus;'`. |
| All other `HTMLParser` methods (`reset`, `getpos`, `get_starttag_text`, `goahead`, `parse_*`, `set_cdata_mode`, ...) | Inherited unchanged. |

**Reuse.** One instance can call `handle()` many times. Each call returns only the text for
that call's input, and open tags from an earlier call stay open (`handle('<b>c')` returns
`'**c\n\n'`, and a following `handle('d</b>')` returns `'d**\n\n'`). The reference-link
counter is **not** reset: after `handle('<a href="http://x/">x</a>')` with
`inline_links=False` gives `[x][1]`, the next call numbers its links from `[2]`, and earlier
URLs are not listed again.

### `tag_callback`

`tag_callback` defaults to `None`. When set, it is called once for every start tag and every
end tag as `tag_callback(self, tag, attrs, start)`. `attrs` is a `dict` (empty for end tags),
and `start` is a bool. A self-closing `<br/>` produces a start call and then an end call.
For `<img>`, `attrs` also holds `'href'` equal to `src`. If the callback returns exactly
`True` (`is True`, so a truthy `1` does not count), html2text's own handling of that tag
event is skipped. Example: a callback that, for `b`, calls `self.o('[B]' if start else '[/B]')`
and returns `True` turns `x<b>y</b>z <i>w</i>` into `'x[B]y[/B]z _w_\n\n'`.

## Settings (instance attributes)

There are 35 user-facing settings. "cfg" names the `config` constant the default comes from.

| Attribute | Type | Default | cfg | Effect (details in the topic files) |
|---|---|---|---|---|
| `body_width` | int/None | `78` (ctor `bodywidth`) | `BODY_WIDTH` | Wrap width. `0`/`None`: no wrapping and no blank-line normalisation. Negative values make `textwrap` raise `ValueError` |
| `baseurl` | str | `''` (ctor) | — | `urljoin` base for `href`/`src` |
| `unicode_snob` | bool | `False` | `UNICODE_SNOB` | Keep Unicode for the entities and charrefs that are otherwise turned into ASCII |
| `escape_snob` | bool | `False` | `ESCAPE_SNOB` | Escape every Markdown-special character in text (`05b`) |
| `links_each_paragraph` | bool | `False` | `LINKS_EACH_PARAGRAPH` | With reference links, list each paragraph's references after that paragraph |
| `inline_links` | bool | `True` | `INLINE_LINKS` | `[t](url)`. When False, reference style `[t][n]` |
| `protect_links` | bool | `False` | `PROTECT_LINKS` | Wrap anchor URLs in `<...>` |
| `wrap_links` | bool | `True` | `WRAP_LINKS` | When False, lines containing a link pattern are not wrapped (does **not** switch to reference links, despite the docs) |
| `wrap_list_items` | bool | `False` | `WRAP_LIST_ITEMS` | Wrap list-item lines too |
| `wrap_tables` | bool | `False` | `WRAP_TABLES` | Wrap lines containing `" \| "` too |
| `google_doc` | bool | `False` | — | Google-Docs export mode (`05b`) |
| `ul_item_mark` | str | `'*'` | — | Bullet for `<ul>` items |
| `emphasis_mark` | str | `'_'` | — | Mark for em/i/u |
| `strong_mark` | str | `'**'` | — | Mark for strong/b |
| `single_line_break` | bool | `False` | `SINGLE_LINE_BREAK` | One newline after blocks instead of two. Visible only when `body_width` is 0 |
| `use_automatic_links` | bool | `True` | `USE_AUTOMATIC_LINKS` | `<url>` when the link text equals the raw href and the href is absolute |
| `hide_strikethrough` | bool | `False` | — | google_doc only: drop line-through text |
| `mark_code` | bool | `False` | `MARK_CODE` | `[code]`/`[/code]` around `<pre>` |
| `backquote_code_style` | bool | `False` | `BACKQUOTE_CODE_STYLE` | Fenced ```` ``` ```` blocks for `<pre>` |
| `wrap_tables` | (see above) | | | |
| `pad_tables` | bool | `False` | `PAD_TABLES` | Pipe tables with aligned columns |
| `default_image_alt` | str | `''` | `DEFAULT_IMAGE_ALT` | Alt text for images without one |
| `tag_callback` | callable/None | `None` | — | see above |
| `open_quote` | str | `'"'` | `OPEN_QUOTE` | Text emitted for `<q>` start |
| `close_quote` | str | `'"'` | `CLOSE_QUOTE` | Text emitted for `</q>` |
| `include_sup_sub` | bool | `False` | `INCLUDE_SUP_SUB` | Keep `<sup>`/`<sub>` tags literally |
| `google_list_indent` | int | `36` | `GOOGLE_LIST_INDENT` | google_doc: pixels per nesting level |
| `ignore_links` | bool | `False` | `IGNORE_ANCHORS` | Drop link markup and keep the text |
| `ignore_mailto_links` | bool | `False` | `IGNORE_MAILTO_LINKS` | Drop markup only for `mailto:` hrefs |
| `ignore_images` | bool | `False` | `IGNORE_IMAGES` | Drop images entirely |
| `images_as_html` | bool | `False` | `IMAGES_AS_HTML` | Always emit `<img ... />` |
| `images_to_alt` | bool | `False` | `IMAGES_TO_ALT` | Emit only the alt text |
| `images_with_size` | bool | `False` | `IMAGES_WITH_SIZE` | `<img ... />` when width or height is present |
| `ignore_emphasis` | bool | `False` | `IGNORE_EMPHASIS` | Drop em/strong marks (not `~~`, not backticks) |
| `bypass_tables` | bool | `False` | `BYPASS_TABLES` | Emit table tags as HTML |
| `ignore_tables` | bool | `False` | `IGNORE_TABLES` | Drop table structure, keep cell text |
| `skip_internal_links` | bool | `True` | `SKIP_INTERNAL_LINKS` | Drop markup of `#fragment` links |

(`wrap_tables` is listed twice only for grouping. The distinct count is 35, plus `out`.)
`decode_errors` is **not** an instance attribute. It exists only as `config.DECODE_ERRORS`
and as the CLI flag.

### Other instance attributes visible in `vars(HTML2Text())`

These are parser and renderer state. Their contents are not part of the contract. A
replacement that wants `vars()` parity can expose them with these initial values:
`a=[]`, `abbr_data=None`, `abbr_list={}`, `abbr_title=None`,
`absolute_url_matcher=re.compile('^[a-zA-Z+]+://')`, `acount=0`, `astack=[]`, `blockquote=0`,
`br_toggle=''`, `cdata_elem=None`, `code=False`, `convert_charrefs=False`, `current_tag=''`,
`drop_white_space=0`, `emphasis=0`, `empty_link=False`, `inheader=False`,
`interesting=re.compile('[&<]')`, `lastWasList=False`, `lastWasNL=False`, `lasttag='???'`,
`lineno=1`, `list=[]`, `list_code_indent=''`, `maybe_automatic_link=None`, `offset=0`,
`outcount=0`, `outtextlist=[]`, `p_p=0`, `pre=False`, `pre_indent=''`, `preceding_data=''`,
`preceding_stressed=False`, `quiet=0`, `quote=False`, `rawdata=''`, `space=False`,
`split_next_td=False`, `start=True`, `startpre=False`, `stressed=False`, `style=0`,
`style_def={}`, `table_start=False`, `tag_stack=[]`, `td_count=0`.
The scheme matcher `^[a-zA-Z+]+://` matches what the output shows: automatic `<url>` links
are produced only for hrefs that start with such a scheme (`04b-links.md`).

## `html2text.elements`

- `AnchorElement(attrs: Dict[str, Optional[str]], count: int, outcount: int)`, with
  `__slots__ = ('attrs', 'count', 'outcount')` holding the arguments.
- `ListElement(name: str, num: int)`, with `__slots__ = ('name', 'num')`.

## `html2text.config` constants (exact values)

Defaults: `UNICODE_SNOB=False`, `ESCAPE_SNOB=False`, `LINKS_EACH_PARAGRAPH=False`,
`BODY_WIDTH=78`, `SKIP_INTERNAL_LINKS=True`, `INLINE_LINKS=True`, `PROTECT_LINKS=False`,
`WRAP_LINKS=True`, `WRAP_LIST_ITEMS=False`, `WRAP_TABLES=False`, `GOOGLE_LIST_INDENT=36`,
`BOLD_TEXT_STYLE_VALUES=('bold', '700', '800', '900')`, `IGNORE_ANCHORS=False`,
`IGNORE_MAILTO_LINKS=False`, `IGNORE_IMAGES=False`, `IMAGES_AS_HTML=False`,
`IMAGES_TO_ALT=False`, `IMAGES_WITH_SIZE=False`, `IGNORE_EMPHASIS=False`, `MARK_CODE=False`,
`BACKQUOTE_CODE_STYLE=False`, `DECODE_ERRORS='strict'`, `DEFAULT_IMAGE_ALT=''`,
`PAD_TABLES=False`, `USE_AUTOMATIC_LINKS=True`, `BYPASS_TABLES=False`, `IGNORE_TABLES=False`,
`SINGLE_LINE_BREAK=False`, `OPEN_QUOTE='"'`, `CLOSE_QUOTE='"'`, `INCLUDE_SUP_SUB=False`,
`TABLE_MARKER_FOR_PAD='special_marker_for_table_padding'`,
`RE_SLASH_CHARS='\\`*_{}[]()#+-.!'` (that is, backslash, backtick, `*_{}[]()#+-.!`).

Compiled patterns (pattern text and flags as reported by `repr`). They are public constants:

| Name | Pattern | Flags | Documented purpose |
|---|---|---|---|
| `RE_SPACE` | `\s\+` | — | "space-only lines" |
| `RE_ORDERED_LIST_MATCHER` | `\d+\.\s` | — | ordered list item |
| `RE_UNORDERED_LIST_MATCHER` | `[-\*\+]\s` | — | unordered list item |
| `RE_MD_CHARS_MATCHER` | `([\\\[\]\(\)])` | — | `\ [ ] ( )` |
| `RE_MD_CHARS_MATCHER_ALL` | ``([`\*_{}\[\]\(\)#!])`` | — | `` ` * _ { } [ ] ( ) # ! `` |
| `RE_LINK` | `(\[.*?\] ?\(.*?\))\|(\[.*?\]:.*?)` | — | inline link or reference definition |
| `RE_TABLE` | ` \| ` | — | a cell separator |
| `RE_MD_DOT_MATCHER` | line start, optional whitespace and digits, a `.`, then a lookahead for whitespace | MULTILINE, VERBOSE | `1. ` at line start |
| `RE_MD_PLUS_MATCHER` | line start, optional whitespace, `+`, lookahead whitespace | MULTILINE, VERBOSE | `+ ` at line start |
| `RE_MD_DASH_MATCHER` | line start, optional whitespace, `-`, lookahead whitespace or `-` | MULTILINE, VERBOSE | `- `, `--` at line start |
| `RE_MD_BACKSLASH_MATCHER` | a backslash followed (lookahead) by one of `` \`*_{}[]()#+-.! `` | VERBOSE | backslash before an escapable char |

`UNIFIABLE` (named entity → ASCII, 38 entries): `aacute acirc agrave aring atilde auml`→`a`,
`aelig`→`ae`, `copy`→`(C)`, `eacute ecirc egrave euml`→`e`, `iacute icirc igrave iuml`→`i`,
`larr`→`<-`, `ldquo rdquo`→`"`, `lsquo rsquo`→`'`, `lrm rlm`→`''`, `mdash`→`--`,
`ndash`→`-`, `middot`→`*`, `nbsp`→`' '`, `oacute ocirc ograve otilde ouml`→`o`,
`oelig`→`oe`, `rarr`→`->`, `uacute ucirc ugrave uuml`→`u`.
