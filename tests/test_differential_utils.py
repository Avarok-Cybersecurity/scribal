"""Differential tests of the ``utils`` helpers against html2text 2025.4.15 itself, called as a
black box. Each helper gets random inputs; results, or the exception type, must agree."""

import itertools
import re
from typing import Any, Callable

import pytest

import scribal

oracle = pytest.importorskip("html2text")
if oracle.HTML2Text is scribal.HTML2Text or oracle.__version__ != (2025, 4, 15):
    pytest.skip("html2text 2025.4.15 itself is required as the oracle", allow_module_level=True)

from hypothesis import given, settings as hsettings, strategies as st  # noqa: E402

CSS = st.text(alphabet=" \t\n:;{}@.#,-*/\"'aAbBcxyz0123456789", max_size=40)
MD = st.text(alphabet=" \t\n\\`*_{}[]()<>#+-.!|=:~ab1234567890 é", max_size=40)
STYLE = st.dictionaries(
    st.sampled_from(["list-style-type", "font-family", "font-style", "font-weight",
                     "text-decoration", "height", "margin-left", "color"]),
    st.sampled_from(["", "disc", "decimal", "none", "courier new", "Consolas", "italic",
                     "bold", "700", "line-through", "underline", "12pt", "red"]),
    max_size=4,
)
ATTRS = st.dictionaries(st.sampled_from(["class", "style", "start", "href"]),
                        st.one_of(st.none(), CSS, st.sampled_from(["1", "-3", "x", " 7 "])),
                        max_size=3)
TABLE = st.lists(st.text(alphabet=" |-:abcé一", max_size=12), max_size=6)


def outcome(f: Callable[..., Any], *args: Any) -> Any:
    try:
        return ("ok", f(*args))
    except Exception as e:  # the exception type is the observable result
        return ("raises", type(e).__name__)


def same(name: str, *args: Any) -> None:
    assert outcome(getattr(scribal.utils, name), *args) == outcome(getattr(oracle.utils, name), *args)


@hsettings(max_examples=300, deadline=None)
@given(CSS)
def test_css_helpers(text: str) -> None:
    same("dumb_property_dict", text)
    same("dumb_css_parser", text)


@hsettings(max_examples=300, deadline=None)
@given(MD, st.booleans())
def test_escaping_and_wrapping(text: str, flag: bool) -> None:
    same("escape_md", text)
    same("escape_md_section", text, flag)
    same("skipwrap", text, flag, not flag, flag)
    same("hn", text)


@hsettings(max_examples=300, deadline=None)
@given(STYLE, ATTRS, st.dictionaries(st.sampled_from([".a", ".b", "x"]), STYLE, max_size=2))
def test_style_helpers(style: dict, attrs: dict, style_def: dict) -> None:
    for name in ("google_list_style", "google_has_height", "google_text_emphasis",
                 "google_fixed_width_font"):
        same(name, style)
    same("element_style", attrs, style_def, style)
    same("list_numbering_start", attrs)


@hsettings(max_examples=300, deadline=None)
@given(TABLE, st.integers(min_value=0, max_value=3))
def test_table_padding(lines: list, margin: int) -> None:
    same("reformat_table", list(lines), margin)
    same("pad_tables_in_text", "\n".join(["<!-- p -->", *lines, "<!-- p -->", "tail"]), margin)


SAMPLES = ["".join(t) for n in range(5) for t in itertools.product(" \n\\-+.1a*#|`", repeat=n)]


def comparable(value: Any) -> Any:
    """A compiled pattern as its flags and what it finds in every short sample string (scribal
    writes its patterns, and their VERBOSE comments, itself); any other value as it is."""
    if isinstance(value, re.Pattern):
        return (value.flags, [[m.span() for m in value.finditer(t)] for t in SAMPLES])
    return value


def test_tables_are_equal() -> None:
    assert scribal.utils.control_character_replacements == oracle.utils.control_character_replacements
    assert scribal.utils.unifiable_n == oracle.utils.unifiable_n
    for name in dir(oracle.config):
        if name.isupper():
            assert comparable(getattr(scribal.config, name)) == comparable(getattr(oracle.config, name)), name


@pytest.mark.parametrize("snob", [False, True])
def test_a_changed_entity_table_is_used(snob: bool) -> None:
    html = "&eacute; &#233; &zzz; &copy; a&nbsp;b"
    saved = {m: dict(m.config.UNIFIABLE) for m in (scribal, oracle)}
    try:
        results = []
        for m in (scribal, oracle):
            h = m.HTML2Text()
            h.unicode_snob = snob
            m.config.UNIFIABLE.update({"eacute": "E!", "zzz": "Z"})
            del m.config.UNIFIABLE["copy"]
            results.append((h.handle(html), h.entityref("zzz"), dict(m.config.UNIFIABLE)))
        assert results[0] == results[1]
    finally:
        for m, table in saved.items():
            m.config.UNIFIABLE.clear()
            m.config.UNIFIABLE.update(table)
