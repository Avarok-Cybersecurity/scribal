"""Default values and patterns, under html2text's ``config`` names.

Changing a constant here before creating an ``HTML2Text`` changes that instance's default,
as with html2text.
"""

import re

from . import _scribal

UNICODE_SNOB = False
ESCAPE_SNOB = False
LINKS_EACH_PARAGRAPH = False
BODY_WIDTH = 78
SKIP_INTERNAL_LINKS = True
INLINE_LINKS = True
PROTECT_LINKS = False
WRAP_LINKS = True
WRAP_LIST_ITEMS = False
WRAP_TABLES = False
GOOGLE_LIST_INDENT = 36
BOLD_TEXT_STYLE_VALUES = ("bold", "700", "800", "900")
IGNORE_ANCHORS = False
IGNORE_MAILTO_LINKS = False
IGNORE_IMAGES = False
IMAGES_AS_HTML = False
IMAGES_TO_ALT = False
IMAGES_WITH_SIZE = False
IGNORE_EMPHASIS = False
MARK_CODE = False
BACKQUOTE_CODE_STYLE = False
DECODE_ERRORS = "strict"
DEFAULT_IMAGE_ALT = ""
PAD_TABLES = False
USE_AUTOMATIC_LINKS = True
BYPASS_TABLES = False
IGNORE_TABLES = False
SINGLE_LINE_BREAK = False
OPEN_QUOTE = '"'
CLOSE_QUOTE = '"'
INCLUDE_SUP_SUB = False
TABLE_MARKER_FOR_PAD = "special_marker_for_table_padding"

RE_SPACE = re.compile(r"\s\+")
RE_ORDERED_LIST_MATCHER = re.compile(r"\d+\.\s")
RE_UNORDERED_LIST_MATCHER = re.compile(r"[-\*\+]\s")
RE_MD_CHARS_MATCHER = re.compile(r"([\\\[\]\(\)])")
RE_MD_CHARS_MATCHER_ALL = re.compile(r"([`\*_{}\[\]\(\)#!])")
RE_LINK = re.compile(r"(\[.*?\] ?\(.*?\))|(\[.*?\]:.*?)")
RE_TABLE = re.compile(r" \| ")
RE_MD_DOT_MATCHER = re.compile(
    r"""
    ^         # line start
    (\s*\d+)  # indent and number
    (\.)      # the dot
    (?=\s)    # then whitespace
    """,
    re.MULTILINE | re.VERBOSE,
)
RE_MD_PLUS_MATCHER = re.compile(
    r"""
    ^         # line start
    (\s*)     # indent
    (\+)      # the plus
    (?=\s)    # then whitespace
    """,
    flags=re.MULTILINE | re.VERBOSE,
)
RE_MD_DASH_MATCHER = re.compile(
    r"""
    ^         # line start
    (\s*)     # indent
    (-)       # the dash
    (?=\s|-)  # then whitespace or another dash
    """,
    flags=re.MULTILINE | re.VERBOSE,
)
RE_SLASH_CHARS = r"\`*_{}[]()#+-.!"
RE_MD_BACKSLASH_MATCHER = re.compile(
    r"""
    (\\)          # a backslash
    (?=[%s])      # before an escapable character
    """
    % re.escape(RE_SLASH_CHARS),
    flags=re.VERBOSE,
)

UNIFIABLE, _UNIFIABLE_N, _CONTROL = _scribal.tables()
