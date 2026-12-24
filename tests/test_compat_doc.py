"""docs/COMPAT.md and docs/compat/*.md must have a row for every public name, setting,
command-line flag and config constant that scribal has."""

from pathlib import Path
from typing import Iterable

import pytest

import scribal
from scribal import _cli_options, _settings, config, utils

COMPAT = Path(__file__).resolve().parent.parent / "docs" / "compat"
SCRIBAL_ONLY = {"_cli_options", "_converter", "_parser", "_scribal", "_settings"}


def missing(page: str, names: Iterable[str]) -> list:
    text = (COMPAT / page).read_text(encoding="utf-8")
    return [n for n in names if f"`{n}" not in text]


@pytest.mark.parametrize(
    "page,names",
    [
        ("settings.md", _settings.NAMES),
        ("cli.md", [f for o in _cli_options.OPTIONS + _cli_options.LAST for f in o.flags]),
        ("config-utils.md", [f"config.{n}" for n in dir(config) if n.isupper() and not n.startswith("_")]),
        ("config-utils.md", [f"utils.{n}" for n in dir(utils)
                             if not n.startswith("_") and n[0].islower() and n not in {"config", "html"}]),
        ("modules.md", [n for n in dir(scribal)
                        if n not in SCRIBAL_ONLY and not (n.startswith("__") and n != "__version__")]),
    ],
)
def test_every_name_has_a_row(page: str, names: Iterable[str]) -> None:
    assert missing(page, names) == []
