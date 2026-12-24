"""The CPython html.parser revision scribal selects: the version table and what it picks for
the running interpreter."""

import os
import sys

import pytest

import scribal
from scribal import _parser, _scribal
from scribal._converter import _read_settings


def test_table_is_ordered_and_names_only_known_revisions() -> None:
    starts = [start for start, _ in _parser.TABLE]
    assert starts == sorted(starts) and len(set(starts)) == len(starts)
    lines = {start[:2] for start in starts}
    assert all((*line, 0) in starts for line in lines), "every line starts at its .0 release"
    assert {rev for _, rev in _parser.TABLE} == set(_scribal.PARSER_REVISIONS)
    assert set(_parser.NEWEST_CHECKED) == lines


@pytest.mark.parametrize(
    "version, revision",
    [
        ((3, 9, 1), "3.9.0"),
        ((3, 9, 23), "3.9.2"),
        ((3, 9, 25), "3.10.20"),
        ((3, 10, 18), "3.10.0"),
        ((3, 10, 22), "3.10.21"),
        ((3, 11, 14), "3.10.19"),
        ((3, 12, 13), "3.10.20"),
        ((3, 13, 3), "3.10.0"),
        ((3, 13, 5), "3.13.4"),
        ((3, 13, 7), "3.13.6"),
        ((3, 13, 9), "3.13.8"),
        ((3, 13, 14), "3.13.10"),
        ((3, 13, 18), "3.13.15"),
        ((3, 14, 0), "3.13.8"),
        ((3, 14, 6), "3.13.10"),
        ((3, 15, 3), "3.13.15"),
    ],
)
def test_checked_releases_map_to_their_revision(version: tuple, revision: str) -> None:
    assert _parser.revision_for(version) == (revision, True)


def test_releases_past_the_table_take_the_last_row_unchecked() -> None:
    assert _parser.revision_for((3, 13, 19)) == ("3.13.15", False)
    assert _parser.revision_for((3, 16, 0)) == ("3.13.15", False)
    assert _parser.revision_for((3, 15, 0), final=False) == ("3.13.15", False)
    with pytest.raises(RuntimeError):
        _parser.revision_for((3, 8, 20))


def test_the_running_interpreter_gets_its_revision() -> None:
    final = sys.version_info.releaselevel == "final"
    expected = _parser.revision_for(tuple(sys.version_info[:3]), final)
    assert (scribal._parser_revision, scribal._parser_revision_checked) == expected
    # CI sets this where the interpreter is one the table was checked against.
    if os.environ.get("SCRIBAL_REQUIRE_CHECKED") == "1":
        assert scribal._parser_revision_checked, f"CPython {sys.version} is not in the table"


def test_the_extension_refuses_an_unknown_revision() -> None:
    settings = _read_settings(scribal.HTML2Text())
    with pytest.raises(ValueError, match="unknown parser revision"):
        _scribal.Core(settings, "3.13.3")
