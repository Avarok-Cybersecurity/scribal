"""Differential tests: scribal against html2text 2025.4.15, used as a black-box oracle.

The oracle must be installed in the test environment (``pip install html2text==2025.4.15``);
without it these tests are skipped. Documents, settings and widths are random, and outputs
are compared byte for byte.
"""

import os
import random
from typing import Any, Callable, Dict, List

import pytest

import htmlgen
import scribal
from probes import PROBES

oracle = pytest.importorskip("html2text")
if oracle.HTML2Text is scribal.HTML2Text or oracle.__version__ != (2025, 4, 15):
    pytest.skip("html2text 2025.4.15 itself is required as the oracle", allow_module_level=True)

from hypothesis import HealthCheck, given, settings as hsettings, strategies as st  # noqa: E402

CHUNKS = 8
# The number of seeded documents compared; 4,000 keeps CI quick, and a larger budget
# (SCRIBAL_DIFF_CASES=20000) is a deeper search for new differences.
CASES_PER_CHUNK = int(os.environ.get("SCRIBAL_DIFF_CASES", "4000")) // CHUNKS
# The first seed; 0 replays the CI corpus, another value (SCRIBAL_DIFF_SEED) searches afresh.
FIRST_SEED = int(os.environ.get("SCRIBAL_DIFF_SEED", "0"))


def convert(module: Any, html: str, chosen: Dict[str, Any], width: int) -> str:
    h = module.HTML2Text(bodywidth=width)
    for name, value in chosen.items():
        setattr(h, name, value)
    try:
        return h.handle(html)
    except Exception as e:  # the exception type and message are part of the interface
        return f"!!{type(e).__name__}: {e}"


def pieces(module: Any, html: str, chosen: Dict[str, Any], width: int) -> List[str]:
    out: List[str] = []
    h = module.HTML2Text(out=out.append, bodywidth=width)
    for name, value in chosen.items():
        setattr(h, name, value)
    try:
        h.feed(html)
        h.finish()
    except Exception as e:
        out.append(f"!!{type(e).__name__}: {e}")
    return out


def assert_same(fn: Callable[..., Any], html: str, chosen: Dict[str, Any], width: int) -> None:
    want = fn(oracle, html, chosen, width)
    got = fn(scribal, html, chosen, width)
    assert got == want, f"html={html!r} settings={chosen!r} width={width}"


@pytest.mark.parametrize("chunk", range(CHUNKS))
def test_random_documents_match(chunk: int) -> None:
    start = FIRST_SEED + chunk * CASES_PER_CHUNK
    for seed in range(start, start + CASES_PER_CHUNK):
        rng = random.Random(seed)
        html, chosen, width = htmlgen.document(rng), htmlgen.settings(rng), htmlgen.width(rng)
        assert_same(convert, html, chosen, width)


def test_out_callback_pieces_match() -> None:
    for seed in range(400):
        rng = random.Random(10_000 + seed)
        html, chosen, width = htmlgen.document(rng), htmlgen.settings(rng), htmlgen.width(rng)
        assert_same(pieces, html, chosen, width)


def chunked(module: Any, html: str, cuts: List[int], width: int) -> str:
    h = module.HTML2Text(bodywidth=width)
    bounds = [0, *cuts, len(html)]
    try:
        for a, b in zip(bounds, bounds[1:]):
            h.feed(html[a:b])
        return h.finish()
    except Exception as e:
        return f"!!{type(e).__name__}: {e}"


def test_chunked_feeding_matches() -> None:
    for seed in range(400):
        rng = random.Random(20_000 + seed)
        html, width = htmlgen.document(rng), htmlgen.width(rng)
        cuts = sorted(rng.randrange(len(html) + 1) for _ in range(rng.randint(1, 8)))
        assert chunked(scribal, html, cuts, width) == chunked(oracle, html, cuts, width), (
            f"html={html!r} cuts={cuts}"
        )


@pytest.mark.parametrize("html", PROBES)
def test_parser_revision_probes_match(html: str) -> None:
    assert_same(convert, html, {}, 78)


def test_reused_instance_matches() -> None:
    rng = random.Random(7)
    docs = [htmlgen.document(rng) for _ in range(60)]
    a, b = oracle.HTML2Text(), scribal.HTML2Text()
    for html in docs:
        assert b.handle(html) == a.handle(html), html


TOKENS = (
    [f"<{t}>" for t in htmlgen.TAGS]
    + [f"</{t}>" for t in htmlgen.TAGS]
    + htmlgen.WORDS
    + htmlgen.ENTITIES
    + htmlgen.EXTRAS
    + ['<a href="http://e.com/x">', '<img src="i.png" alt="a" width=1>', "<ol start=3>"]
)
SETTING_VALUES = {name: st.booleans() for name in htmlgen.BOOLS}
SETTING_VALUES.update(
    ul_item_mark=st.sampled_from(["*", "-", "+"]),
    emphasis_mark=st.sampled_from(["_", "*"]),
    baseurl=st.sampled_from(["", "http://base.com/dir/"]),
)


@hsettings(max_examples=300, deadline=None, suppress_health_check=[HealthCheck.too_slow])
@given(
    tokens=st.lists(st.sampled_from(TOKENS), max_size=30),
    chosen=st.fixed_dictionaries({}, optional=SETTING_VALUES),
    width=st.sampled_from([0, 1, 10, 20, 78]),
)
def test_hypothesis_documents_match(tokens: List[str], chosen: Dict[str, Any], width: int) -> None:
    assert_same(convert, "".join(tokens), chosen, width)
