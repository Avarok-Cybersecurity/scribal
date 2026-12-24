"""The settings table: every ``HTML2Text`` setting, its type, where its default comes from,
and the command-line option that sets it. ``HTML2Text`` and ``scribal.cli`` both read it."""

from typing import NamedTuple, Optional, Tuple

from . import config


class Setting(NamedTuple):
    name: str
    #: The ``config`` constant holding the default, or None when ``fixed`` holds it.
    cfg: Optional[str]
    fixed: object


SETTINGS: Tuple[Setting, ...] = (
    Setting("body_width", "BODY_WIDTH", None),
    Setting("baseurl", None, ""),
    Setting("unicode_snob", "UNICODE_SNOB", None),
    Setting("escape_snob", "ESCAPE_SNOB", None),
    Setting("links_each_paragraph", "LINKS_EACH_PARAGRAPH", None),
    Setting("inline_links", "INLINE_LINKS", None),
    Setting("protect_links", "PROTECT_LINKS", None),
    Setting("wrap_links", "WRAP_LINKS", None),
    Setting("wrap_list_items", "WRAP_LIST_ITEMS", None),
    Setting("wrap_tables", "WRAP_TABLES", None),
    Setting("google_doc", None, False),
    Setting("ul_item_mark", None, "*"),
    Setting("emphasis_mark", None, "_"),
    Setting("strong_mark", None, "**"),
    Setting("single_line_break", "SINGLE_LINE_BREAK", None),
    Setting("use_automatic_links", "USE_AUTOMATIC_LINKS", None),
    Setting("hide_strikethrough", None, False),
    Setting("mark_code", "MARK_CODE", None),
    Setting("backquote_code_style", "BACKQUOTE_CODE_STYLE", None),
    Setting("pad_tables", "PAD_TABLES", None),
    Setting("default_image_alt", "DEFAULT_IMAGE_ALT", None),
    Setting("open_quote", "OPEN_QUOTE", None),
    Setting("close_quote", "CLOSE_QUOTE", None),
    Setting("include_sup_sub", "INCLUDE_SUP_SUB", None),
    Setting("google_list_indent", "GOOGLE_LIST_INDENT", None),
    Setting("ignore_links", "IGNORE_ANCHORS", None),
    Setting("ignore_mailto_links", "IGNORE_MAILTO_LINKS", None),
    Setting("ignore_images", "IGNORE_IMAGES", None),
    Setting("images_as_html", "IMAGES_AS_HTML", None),
    Setting("images_to_alt", "IMAGES_TO_ALT", None),
    Setting("images_with_size", "IMAGES_WITH_SIZE", None),
    Setting("ignore_emphasis", "IGNORE_EMPHASIS", None),
    Setting("bypass_tables", "BYPASS_TABLES", None),
    Setting("ignore_tables", "IGNORE_TABLES", None),
    Setting("skip_internal_links", "SKIP_INTERNAL_LINKS", None),
)

NAMES: Tuple[str, ...] = tuple(s.name for s in SETTINGS)


def default(setting: Setting) -> object:
    """The current default: read from ``config`` at call time, as html2text does."""
    return getattr(config, setting.cfg) if setting.cfg else setting.fixed


def defaults() -> "dict[str, object]":
    return {s.name: default(s) for s in SETTINGS}
