# Compatibility: the HTML2Text class

This page lists the constructor, methods and attributes of `HTML2Text` and whether scribal
matches each one. The settings are covered in [settings.md](settings.md).

`scribal.HTML2Text` subclasses `html.parser.HTMLParser`, as html2text's does. The parser
methods take the same arguments, but the work is done by scribal's Rust tokenizer: `feed` and
`close` pass the input straight to it.

| Name | Status | Note |
|---|---|---|
| `HTML2Text(out=None, baseurl='', bodywidth=78)` | same | `bodywidth` defaults to `config.BODY_WIDTH` |
| `handle(data)` | same | one Rust call: tokenize, write, wrap, pad |
| `feed(data)` | same | chunks may split anywhere |
| `finish()` | same | |
| `close()` | same | returns `None` |
| `optwrap(text)` | same | |
| `outtextf(s)` | same | |
| `o(data, puredata=False, force=False)` | same | for use from a `tag_callback` |
| `p()` | same | |
| `pbr()` | same | |
| `soft_br()` | same | |
| `handle_starttag(tag, attrs)` | same | |
| `handle_endtag(tag)` | same | |
| `handle_startendtag(tag, attrs)` | same | inherited |
| `handle_data(data, entity_char=False)` | same | |
| `handle_charref(c)` | same | |
| `handle_entityref(c)` | same | |
| `handle_comment`, `handle_decl`, `handle_pi` | same | inherited; they produce no output |
| `handle_tag(tag, attrs, start)` | same | |
| `charref(name)` | same | |
| `entityref(c)` | same | |
| `google_nest_count(style)` | same | |
| `handle_emphasis(start, tag_style, parent_style)` | differs | not exposed; done inside the Rust writer |
| `previousIndex(attrs)` | differs | not exposed; done inside the Rust writer |
| other `HTMLParser` methods (`reset`, `getpos`, `get_starttag_text`, ...) | same | inherited |
| `tag_callback` | same | called as `tag_callback(self, tag, attrs, start)`; returning `True` skips the tag |
| `out` | same | `outtextf` unless an `out` callback was given |
| `outtextlist` | same | |
| `abbr_title`, `abbr_data`, `abbr_list` | differs | read-only properties |
| `acount`, `outcount` | differs | read-only properties |
| other state attributes (`a`, `astack`, `list`, `p_p`, `pre`, `quiet`, ...) | differs | absent; kept in the Rust core |
| settings (35 attributes) | same | see [settings.md](settings.md) |
| reuse across `handle()` calls | same | open tags and the link counter carry over |

