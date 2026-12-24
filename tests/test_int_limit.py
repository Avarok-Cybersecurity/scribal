"""Integers in the input: list numbers past 64 bits, and the interpreter's limit on the digits
``int()`` reads and ``str()`` writes (``sys.set_int_max_str_digits``, CPython 3.11, 3.10.7 and
3.9.14 on). scribal must follow both as the running interpreter does, with html2text 2025.4.15 as
the black-box oracle.
"""

import sys
from typing import Any, Dict, Iterator

import pytest

import scribal
from scribal import _settings, utils


@pytest.mark.parametrize(
    "version, wording",
    [
        ((3, 9, 2), "short"),
        ((3, 9, 14), "short"),
        ((3, 9, 15), "hint"),
        ((3, 9, 25), "hint"),
        ((3, 10, 7), "short"),
        ((3, 10, 8), "hint"),
        ((3, 11, 0), "hint"),
        ((3, 11, 1), "hint"),
        ((3, 11, 2), "digits"),
        ((3, 12, 0), "digits"),
        ((3, 13, 3), "digits"),
        ((3, 16, 0), "digits"),
    ],
)
def test_limit_wording_follows_the_release(version: Any, wording: str) -> None:
    assert _settings.limit_wording(version) == wording


oracle = pytest.importorskip("html2text")
if oracle.HTML2Text is scribal.HTML2Text or oracle.__version__ != (2025, 4, 15):
    pytest.skip("html2text 2025.4.15 itself is required as the oracle", allow_module_level=True)

from html2text import utils as oracle_utils  # noqa: E402

LIMITED = hasattr(sys, "set_int_max_str_digits")
# 640 is the smallest limit Python accepts; 0 turns the limit off.
LIMITS = [None, 640, 0] if LIMITED else [None]

STARTS = [
    "9223372036854775807",
    "9223372036854775808",
    "-9223372036854775809",
    "99999999999999999999999",
    "-1",
    "0",
    "9" * 639,
    "9" * 640,
    "1" + "0" * 640,
    "9" * 4300,
    "1" + "0" * 4300,
    "1_" * 700 + "1",
]
DOCS = [f"<ol start={s}><li>a<li>b</ol>" for s in STARTS] + [
    f"&#{'1' * 641};",
    f"&#{'1' * 4301};",
    f"&#x{'f' * 5000};",
    "&#99999999999999999999;",
    "&#-1_0;",
]
MARGINS = ["36px", "-37px", "99999999999999999999999px", f"{'9' * 641}px", "-1e3px"]


@pytest.fixture(params=LIMITS, ids=lambda v: f"limit={v}")
def digit_limit(request: Any) -> Iterator[None]:
    if request.param is None:
        yield
        return
    before = sys.get_int_max_str_digits()
    sys.set_int_max_str_digits(request.param)
    try:
        yield
    finally:
        sys.set_int_max_str_digits(before)


def outcome(fn: Any, *args: Any) -> str:
    try:
        return repr(fn(*args))
    except Exception as e:  # the exception type and message are part of the interface
        return f"!!{type(e).__name__}: {e}"


@pytest.mark.parametrize("html", DOCS, ids=lambda h: h[:24])
def test_documents_match(html: str, digit_limit: None) -> None:
    assert outcome(scribal.html2text, html) == outcome(oracle.html2text, html)


@pytest.mark.parametrize("start", STARTS + ["x", ""], ids=lambda s: s[:24])
def test_list_numbering_start_matches(start: str, digit_limit: None) -> None:
    attrs: Dict[str, Any] = {"start": start}
    want = outcome(oracle_utils.list_numbering_start, attrs)
    assert outcome(utils.list_numbering_start, attrs) == want


@pytest.mark.parametrize("margin", MARGINS)
def test_google_nest_count_matches(margin: str, digit_limit: None) -> None:
    style = {"margin-left": margin}
    want = outcome(oracle.HTML2Text().google_nest_count, style)
    assert outcome(scribal.HTML2Text().google_nest_count, style) == want


# CPython 3.15 specialises `str * int` once a call site is warm, and the specialised path words
# an out-of-range count differently; which one html2text hits depends on what ran before it in
# the process, so on 3.15 either message is the interpreter's (docs/COMPAT.md).
SSIZE_MESSAGES = {
    "!!OverflowError: cannot fit 'int' into an index-sized integer",
    "!!OverflowError: Python int too large to convert to C ssize_t",
}


@pytest.mark.parametrize(
    "margin",
    [
        "99999999999999999999999px",
        "-99999999999999999999999px",
        f"{(2**62 - 1) * 36}px",  # a depth whose indent no allocator can hold: MemoryError
        f"{2**62 * 36}px",  # "repeated string is too long"
    ],
)
def test_google_list_depth_past_any_string_matches(margin: str) -> None:
    html = f'<style>.c{{margin-left:{margin}}}</style><ul><li class="c">a</li></ul>'

    def run(module: Any) -> str:
        h = module.HTML2Text()
        h.google_doc = True
        return outcome(h.handle, html)

    got, want = run(scribal), run(oracle)
    if sys.version_info >= (3, 15) and want in SSIZE_MESSAGES:
        assert got in SSIZE_MESSAGES
    else:
        assert got == want
