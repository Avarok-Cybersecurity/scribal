"""Replays every recorded case of docs/spec/golden.jsonl (library) and cli.jsonl (command line)
against the installed scribal."""

import base64
import builtins
import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

import scribal
from scribal import _parser

SPEC = Path(__file__).resolve().parent.parent / "docs" / "spec"


def _jsonl(name: str) -> list:
    # Split on "\n" only: str.splitlines() would also split at U+2028 inside JSON strings.
    text = (SPEC / name).read_text("utf-8")
    return [json.loads(line) for line in text.split("\n") if line]


GOLDEN = _jsonl("golden.jsonl")
CLI = _jsonl("cli.jsonl")

# The recorded runs named the program "html2text"; argparse takes the name from argv[0].
RUN_AS_HTML2TEXT = "import sys; sys.argv[0] = 'html2text'; from scribal.cli import main; main()"


# The library cases were recorded with html2text on CPython 3.13.3, so they are replayed with
# that interpreter's html.parser revision whichever interpreter runs them.
GOLDEN_REVISION = _parser.revision_for((3, 13, 3))[0]


@pytest.fixture
def golden_parser(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(_parser, "REVISION", GOLDEN_REVISION)


def convert(case: dict) -> str:
    kwargs = {"baseurl": case["baseurl"]}
    if case["bodywidth"] is not None:
        kwargs["bodywidth"] = case["bodywidth"]
    h = scribal.HTML2Text(**kwargs)
    for name, value in case["options"].items():
        setattr(h, name, value)
    return h.handle(case["html"])


@pytest.mark.parametrize("case", GOLDEN, ids=[f"{i + 1}-{c['tag']}" for i, c in enumerate(GOLDEN)])
def test_golden(case: dict, golden_parser: None) -> None:
    if case.get("error"):
        with pytest.raises(getattr(builtins, case["error"])):
            convert(case)
    else:
        assert convert(case) == case["out"]


def _argparse_layout_matches(case: dict) -> bool:
    # Help text was recorded under CPython 3.13, whose argparse layout differs from earlier
    # versions' (heading and option formatting); upstream prints the same on each version.
    return not ({"-h", "--help"} & set(case["args"])) or sys.version_info >= (3, 13)


def _newlines(text: str) -> str:
    # On Windows, what the command prints through text-mode sys.stdout (argparse's --version
    # and help, the decode warning) arrives as CRLF, as html2text's own command prints it
    # there. The cases were recorded on POSIX, so on Windows both sides are compared with LF.
    return text.replace("\r\n", "\n") if sys.platform == "win32" else text


@pytest.mark.parametrize("case", CLI, ids=[f"{i + 1}-{' '.join(c['args'])[:40]}" for i, c in enumerate(CLI)])
def test_cli(case: dict, tmp_path: Path) -> None:
    if not _argparse_layout_matches(case):
        pytest.skip("help layout recorded with CPython 3.13 argparse")
    files = tmp_path / "clifiles"
    files.mkdir()
    for name, data in case["files_base64"].items():
        (files / name).write_bytes(base64.b64decode(data))
    env = dict(os.environ, COLUMNS="80", PYTHONIOENCODING="utf-8")
    run = subprocess.run(
        [sys.executable, "-c", RUN_AS_HTML2TEXT, *case["args"]],
        input=case["stdin"].encode("utf-8"),
        capture_output=True,
        cwd=tmp_path,
        env=env,
    )
    assert _newlines(run.stdout.decode("utf-8")) == _newlines(case["stdout"])
    assert run.returncode == case["exit"]
    lines = [line for line in run.stderr.decode("utf-8").splitlines() if line.strip()]
    assert (lines[-1] if lines else "") == case["stderr_last_line"]
