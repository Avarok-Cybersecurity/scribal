"""Helper functions under html2text's ``utils`` names. The work is done by the Rust core."""

import html  # noqa: F401  (re-exported, as in html2text)
from typing import Dict, List, Optional

from . import _scribal, _settings, config

control_character_replacements: Dict[int, int] = dict(config._CONTROL)
unifiable_n: Dict[int, str] = dict(config._UNIFIABLE_N)


def hn(tag: str) -> int:
    return _scribal.hn(tag)


def dumb_property_dict(style: str) -> Dict[str, str]:
    return _scribal.dumb_property_dict(style)


def dumb_css_parser(data: str) -> Dict[str, Dict[str, str]]:
    return _scribal.dumb_css_parser(data)


def _attr(attrs: Dict[str, Optional[str]], name: str) -> Optional[str]:
    if name not in attrs:
        return None
    value = attrs[name]
    assert value is not None
    return value


def element_style(
    attrs: Dict[str, Optional[str]],
    style_def: Dict[str, Dict[str, str]],
    parent_style: Dict[str, str],
) -> Dict[str, str]:
    return _scribal.element_style(
        _attr(attrs, "class"), _attr(attrs, "style"), style_def, parent_style
    )


def google_list_style(style: Dict[str, str]) -> str:
    return _scribal.google_list_style(style)


def google_has_height(style: Dict[str, str]) -> bool:
    return "height" in style


def google_text_emphasis(style: Dict[str, str]) -> List[str]:
    return _scribal.google_text_emphasis(style)


def google_fixed_width_font(style: Dict[str, str]) -> bool:
    return _scribal.google_fixed_width_font(style)


def list_numbering_start(attrs: Dict[str, Optional[str]]) -> int:
    limit = _settings.int_limit()
    return int(_scribal.list_numbering_start(_attr(attrs, "start"), *limit))


def skipwrap(para: str, wrap_links: bool, wrap_list_items: bool, wrap_tables: bool) -> bool:
    return _scribal.skipwrap(para, wrap_links, wrap_list_items, wrap_tables)


def escape_md(text: str) -> str:
    return _scribal.escape_md(text)


def escape_md_section(text: str, snob: bool = False) -> str:
    return _scribal.escape_md_section(text, snob)


def reformat_table(lines: List[str], right_margin: int) -> List[str]:
    return _scribal.reformat_table(lines, right_margin)


def pad_tables_in_text(text: str, right_margin: int = 1) -> str:
    return _scribal.pad_tables_in_text(text, right_margin)
