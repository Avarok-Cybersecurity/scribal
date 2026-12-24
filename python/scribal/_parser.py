"""Which CPython ``html.parser`` scribal reproduces on this interpreter.

html2text parses with the standard library's ``html.parser``, which CPython changed in patch
releases and backported to older lines, so its output depends on the interpreter. The extension
carries every revision; this module picks the one the running CPython ships.
"""

import sys
from typing import Dict, Tuple

from . import _scribal

Version = Tuple[int, int, int]

# From each listed release on, until the next row of the same line, CPython ships the
# html.parser (with _markupbase) of the named revision. A boundary is the first python/cpython
# tag whose Lib/html/parser.py or Lib/_markupbase.py changed in a way html2text can observe;
# a revision is named after the first tag that shipped it.
TABLE: Tuple[Tuple[Version, str], ...] = (
    ((3, 9, 0), "3.9.0"),
    ((3, 9, 2), "3.9.2"),  # v3.9.2: attribute values no longer take trailing commas
    ((3, 9, 24), "3.10.19"),  # v3.9.24: the WHATWG scanning and CDATA sections, backported
    ((3, 9, 25), "3.10.20"),  # v3.9.25: xmp, iframe, noembed, noframes, plaintext are raw text
    ((3, 10, 0), "3.10.0"),  # v3.10.0: _markupbase raises AssertionError instead of error()
    ((3, 10, 19), "3.10.19"),  # v3.10.19: as v3.9.24
    ((3, 10, 20), "3.10.20"),  # v3.10.20: as v3.9.25
    ((3, 10, 21), "3.10.21"),  # v3.10.21: feed() defers parsing of input it cannot use yet
    ((3, 11, 0), "3.10.0"),
    ((3, 11, 14), "3.10.19"),  # v3.11.14: as v3.10.19
    ((3, 11, 15), "3.10.20"),  # v3.11.15: as v3.10.20
    ((3, 11, 16), "3.10.21"),  # v3.11.16: as v3.10.21
    ((3, 12, 0), "3.10.0"),
    ((3, 12, 12), "3.10.19"),  # v3.12.12: as v3.10.19
    ((3, 12, 13), "3.10.20"),  # v3.12.13: as v3.10.20
    ((3, 12, 14), "3.10.21"),  # v3.12.14: as v3.10.21
    ((3, 13, 0), "3.10.0"),
    ((3, 13, 4), "3.13.4"),  # v3.13.4: html5-exact attribute references, <![CDATA[ only
    ((3, 13, 6), "3.13.6"),  # v3.13.6: the WHATWG comment, tag and end-of-input scanning
    ((3, 13, 8), "3.13.8"),  # v3.13.8: CDATA sections run to ]]>
    ((3, 13, 10), "3.13.10"),  # v3.13.10: more raw-text elements, references at end of input
    ((3, 13, 15), "3.13.15"),  # v3.13.15: abrupt comment close first, deferred feed()
    ((3, 14, 0), "3.13.8"),
    ((3, 14, 1), "3.13.10"),  # v3.14.1: as v3.13.10
    ((3, 14, 7), "3.13.15"),  # v3.14.7: as v3.13.15
    ((3, 15, 0), "3.13.15"),
)

# The newest release of each line whose html.parser was compared with this table. A later
# release (or a later line) is given the revision of the last row before it, unverified.
NEWEST_CHECKED: Dict[Tuple[int, int], int] = {
    (3, 9): 25,
    (3, 10): 22,
    (3, 11): 18,
    (3, 12): 16,
    (3, 13): 18,
    (3, 14): 11,
    (3, 15): 3,
}


def revision_for(version: Version, final: bool = True) -> Tuple[str, bool]:
    """The revision a CPython release ships, and whether that release was checked (``final``
    is False for alphas, betas and release candidates, which are never checked)."""
    rows = [revision for start, revision in TABLE if start <= version]
    if not rows:
        raise RuntimeError(f"scribal needs CPython 3.9 or later, not {version}")
    newest = NEWEST_CHECKED.get(version[:2])
    checked = final and newest is not None and version[2] <= newest
    return rows[-1], checked


_unknown = sorted({revision for _, revision in TABLE} - set(_scribal.PARSER_REVISIONS))
if _unknown:
    raise ImportError(f"the parser table names revisions the extension lacks: {_unknown}")

REVISION, CHECKED = revision_for(
    tuple(sys.version_info[:3]), sys.version_info.releaselevel == "final"
)
