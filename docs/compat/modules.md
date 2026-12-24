# Compatibility: modules and module-level names

This page lists html2text's modules and the names its top-level module exports, with the
scribal equivalent of each. The summary and the migration note are in [COMPAT.md](../COMPAT.md).

## Modules

| html2text | scribal | Status | Note |
|---|---|---|---|
| `html2text` | `scribal` | differs | another name. Use `import scribal as html2text`. No top-level `html2text` is installed |
| `html2text.config` | `scribal.config` | same | |
| `html2text.utils` | `scribal.utils` | same | |
| `html2text.elements` | `scribal.elements` | same | |
| `html2text.cli` | `scribal.cli` | same | `main()` |
| `html2text.__main__` | `scribal.__main__` | same | `python -m scribal` |
| `html2text._typing` | `scribal._typing` | same | `OutCallback` |
| `html2text._version` | `scribal._version` | differs | scribal's own version. `compat_version = "2025.4.15"` is added |
| `py.typed` marker | `py.typed` marker | same | PEP 561 |

## Module-level names

| Name | Status | Note |
|---|---|---|
| `html2text` | same | the module function `html2text(html, baseurl='', bodywidth=None)` |
| `HTML2Text` | same | see [api.md](api.md) |
| `config` | same | |
| `utils` | same | |
| `elements` | same | |
| `AnchorElement` | same | |
| `ListElement` | same | |
| `OutCallback` | same | |
| `control_character_replacements` | same | re-exported from `utils` |
| `dumb_css_parser` | same | re-exported from `utils` |
| `element_style` | same | re-exported from `utils` |
| `escape_md` | same | re-exported from `utils` |
| `escape_md_section` | same | re-exported from `utils` |
| `google_fixed_width_font` | same | re-exported from `utils` |
| `google_has_height` | same | re-exported from `utils` |
| `google_list_style` | same | re-exported from `utils` |
| `google_text_emphasis` | same | re-exported from `utils` |
| `hn` | same | re-exported from `utils` |
| `list_numbering_start` | same | re-exported from `utils` |
| `pad_tables_in_text` | same | re-exported from `utils` |
| `skipwrap` | same | re-exported from `utils` |
| `unifiable_n` | same | re-exported from `utils` |
| `wrap` | same | `textwrap.wrap` itself |
| `urlparse` | same | the module `urllib.parse` |
| `html` | same | standard-library module |
| `re` | same | standard-library module |
| `string` | same | standard-library module |
| `Dict` | same | `typing` alias |
| `List` | same | `typing` alias |
| `Optional` | same | `typing` alias |
| `Tuple` | same | `typing` alias |
| `Union` | same | `typing` alias |
| `_typing` | same | |
| `_version` | differs | see Modules |
| `__doc__` | same | |
| `__version__` | differs | `(0, 1, 0)`, scribal's version, not `(2025, 4, 15)` |
| `__version_tuple__` | differs | as `__version__` |
| `_parser_revision` | added | the CPython `html.parser` revision reproduced on this interpreter, e.g. `"3.13.15"` on CPython 3.13.18 (see [COMPAT.md](../COMPAT.md#the-interpreters-htmlparser)) |
| `_parser_revision_checked` | added | `True` when this CPython release was checked against the revision table; `False` for a newer release, which gets the last known revision of its line |
