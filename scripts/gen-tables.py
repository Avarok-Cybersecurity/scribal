"""Generate scribal-core's Unicode and entity tables from the running CPython.

The tables reproduce the character classes CPython 3.13 uses (str.isalnum, str.isspace,
str.isprintable, Unicode decimal digits for regex \\d) and the WHATWG named character references as
CPython's html.entities.html5 lists them. Run with --check to verify the committed copies.
"""

import html.entities
import sys
import unicodedata
from pathlib import Path

DATA = Path(__file__).resolve().parent.parent / "crates" / "scribal-core" / "data"


def ranges(pred):
    out, start = [], None
    for cp in range(0x110000):
        ok = pred(chr(cp))
        if ok and start is None:
            start = cp
        elif not ok and start is not None:
            out.append((start, cp - 1))
            start = None
    if start is not None:
        out.append((start, 0x10FFFF))
    return "".join(f"{a:x} {b:x}\n" for a, b in out)


def entities():
    lines = []
    for name, value in sorted(html.entities.html5.items()):
        cps = " ".join(f"{ord(c):x}" for c in value)
        lines.append(f"{name} {cps}\n")
    return "".join(lines)


def tables():
    return {
        "alnum.ranges": ranges(str.isalnum),
        "space.ranges": ranges(str.isspace),
        "decimal.ranges": ranges(lambda c: unicodedata.category(c) == "Nd"),
        "nonprintable.ranges": ranges(lambda c: not c.isprintable()),
        "entities.txt": entities(),
    }


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    for name, text in tables().items():
        path = DATA / name
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                stale.append(name)
        else:
            path.write_text(text, encoding="utf-8")
    if stale:
        sys.exit(f"stale tables (run scripts/gen-tables.py): {', '.join(stale)}")
    print("tables: up to date" if check else f"tables written to {DATA}")


if __name__ == "__main__":
    if sys.version_info[:2] != (3, 13):
        sys.exit("generate the tables with CPython 3.13 (the golden data's version)")
    main()
