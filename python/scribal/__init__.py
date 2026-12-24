"""html2text: Turn HTML into equivalent Markdown-structured text."""

import html  # noqa: F401
import re  # noqa: F401
import string  # noqa: F401
import urllib.parse as urlparse  # noqa: F401
from textwrap import wrap  # noqa: F401
from typing import Dict, List, Optional, Tuple, Union  # noqa: F401

from . import _parser, _typing, _version, config, elements, utils  # noqa: F401
from ._converter import HTML2Text
from ._typing import OutCallback  # noqa: F401
from .elements import AnchorElement, ListElement  # noqa: F401
from .utils import (  # noqa: F401
    control_character_replacements,
    dumb_css_parser,
    element_style,
    escape_md,
    escape_md_section,
    google_fixed_width_font,
    google_has_height,
    google_list_style,
    google_text_emphasis,
    hn,
    list_numbering_start,
    pad_tables_in_text,
    skipwrap,
    unifiable_n,
)

# The CPython html.parser revision reproduced here, and whether this interpreter's release was
# checked against the revision table (see _parser).
_parser_revision = _parser.REVISION
_parser_revision_checked = _parser.CHECKED

__version__ = _version.version_tuple
__version_tuple__ = _version.version_tuple


def html2text(html: str, baseurl: str = "", bodywidth: Optional[int] = None) -> str:
    if bodywidth is None:
        bodywidth = config.BODY_WIDTH
    h = HTML2Text(baseurl=baseurl, bodywidth=bodywidth)
    return h.handle(html)
