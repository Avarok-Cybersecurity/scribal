"""Record html2text's output for each document in tests/probes.py into the Rust tests' fixture,
under the html.parser revision of the interpreter running this script.

Run once per revision, with html2text 2025.4.15 (the black-box oracle) and scribal installed:
    python scripts/record-revision-probes.py
Entries for other revisions are kept, so the fixture accumulates one interpreter at a time.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURE = ROOT / "crates" / "scribal-core" / "tests" / "data" / "revision_probes.json"
sys.path.insert(0, str(ROOT / "tests"))

import html2text  # noqa: E402
import scribal  # noqa: E402
from probes import PROBES  # noqa: E402


def convert(html: str) -> str:
    try:
        return html2text.html2text(html)
    except Exception as e:  # the exception type and message are part of the interface
        return f"!!{type(e).__name__}: {e}"


def main() -> None:
    if html2text.HTML2Text is scribal.HTML2Text or html2text.__version__ != (2025, 4, 15):
        sys.exit("html2text 2025.4.15 itself is required as the oracle")
    if not scribal._parser_revision_checked:
        sys.exit(f"CPython {sys.version.split()[0]} is not in the revision table")
    data = json.loads(FIXTURE.read_text("utf-8")) if FIXTURE.exists() else {}
    revision = scribal._parser_revision
    data[revision] = {
        "recorded_with": f"CPython {sys.version.split()[0]}",
        "cases": [{"html": html, "out": convert(html)} for html in PROBES],
    }
    ordered = {key: data[key] for key in sorted(data, key=lambda r: tuple(map(int, r.split("."))))}
    FIXTURE.write_text(json.dumps(ordered, indent=1, ensure_ascii=False) + "\n", "utf-8")
    print(f"{revision}: {len(PROBES)} cases recorded with CPython {sys.version.split()[0]}")


if __name__ == "__main__":
    main()
