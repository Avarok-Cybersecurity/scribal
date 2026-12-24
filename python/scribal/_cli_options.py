"""The command-line options, in html2text's registration order (which fixes the help layout).

Each entry: option strings, the argparse ``dest``, the help text, and how the value reaches the
converter: ``("set", name)`` stores the value in setting ``name`` (its default comes from the
settings table), ``("flag", name, value)`` sets ``name = value`` when the flag is given, and
``("input", None)`` is read by the CLI itself.
"""

from typing import Any, NamedTuple, Tuple


class Option(NamedTuple):
    flags: Tuple[str, ...]
    dest: str
    help: str
    effect: Tuple[Any, ...]
    metavar_type: Any = None


OPTIONS: Tuple[Option, ...] = (
    Option(("--default-image-alt",), "default_image_alt",
           "The default alt string for images with missing ones", ("set", "default_image_alt"), str),
    Option(("--pad-tables",), "pad_tables",
           "pad the cells to equal column width in tables", ("flag", "pad_tables", True)),
    Option(("--no-wrap-links",), "wrap_links",
           "don't wrap links during conversion", ("flag", "wrap_links", False)),
    Option(("--wrap-list-items",), "wrap_list_items",
           "wrap list items during conversion", ("flag", "wrap_list_items", True)),
    Option(("--wrap-tables",), "wrap_tables", "wrap tables", ("flag", "wrap_tables", True)),
    Option(("--ignore-emphasis",), "ignore_emphasis",
           "don't include any formatting for emphasis", ("flag", "ignore_emphasis", True)),
    Option(("--reference-links",), "inline_links",
           "use reference style links instead of inline links", ("flag", "inline_links", False)),
    Option(("--ignore-links",), "ignore_links",
           "don't include any formatting for links", ("flag", "ignore_links", True)),
    Option(("--ignore-mailto-links",), "ignore_mailto_links",
           "don't include mailto: links", ("flag", "ignore_mailto_links", True)),
    Option(("--protect-links",), "protect_links",
           "protect links from line breaks surrounding them with angle brackets",
           ("flag", "protect_links", True)),
    Option(("--ignore-images",), "ignore_images",
           "don't include any formatting for images", ("flag", "ignore_images", True)),
    Option(("--images-as-html",), "images_as_html",
           "Always write image tags as raw html; preserves `height`, `width` and `alt` if possible.",
           ("flag", "images_as_html", True)),
    Option(("--images-to-alt",), "images_to_alt",
           "Discard image data, only keep alt text", ("flag", "images_to_alt", True)),
    Option(("--images-with-size",), "images_with_size",
           "Write image tags with height and width attrs as raw html to retain dimensions",
           ("flag", "images_with_size", True)),
    Option(("-g", "--google-doc"), "google_doc",
           "convert an html-exported Google Document", ("flag", "google_doc", True)),
    Option(("-d", "--dash-unordered-list"), "ul_style_dash",
           "use a dash rather than a star for unordered list items", ("flag", "ul_item_mark", "-")),
    Option(("-e", "--asterisk-emphasis"), "em_style_asterisk",
           "use an asterisk rather than an underscore for emphasized text",
           ("flag", "emphasis_mark", "*", "strong_mark", "__")),
    Option(("-b", "--body-width"), "body_width",
           "number of characters per output line, 0 for no wrap", ("set", "body_width"), int),
    Option(("-i", "--google-list-indent"), "list_indent",
           "number of pixels Google indents nested lists", ("set", "google_list_indent"), int),
    Option(("-s", "--hide-strikethrough"), "hide_strikethrough",
           "hide strike-through text. only relevant when -g is specified as well",
           ("flag", "hide_strikethrough", True)),
    Option(("--escape-all",), "escape_snob",
           "Escape all special characters. Output is less readable, but avoids corner case "
           "formatting issues.", ("flag", "escape_snob", True)),
    Option(("--bypass-tables",), "bypass_tables",
           "Format tables in HTML rather than Markdown syntax.", ("flag", "bypass_tables", True)),
    Option(("--ignore-tables",), "ignore_tables",
           "Ignore table-related tags (table, th, td, tr) while keeping rows.",
           ("flag", "ignore_tables", True)),
    Option(("--single-line-break",), "single_line_break",
           "Use a single line break after a block element rather than two line breaks. "
           "NOTE: Requires --body-width=0", ("flag", "single_line_break", True)),
    Option(("--unicode-snob",), "unicode_snob",
           "Use unicode throughout document", ("flag", "unicode_snob", True)),
    Option(("--no-automatic-links",), "use_automatic_links",
           "Do not use automatic links wherever applicable", ("flag", "use_automatic_links", False)),
    Option(("--no-skip-internal-links",), "skip_internal_links",
           "Do not skip internal links", ("flag", "skip_internal_links", False)),
    Option(("--links-after-para",), "links_each_paragraph",
           "Put links after each paragraph instead of document", ("flag", "links_each_paragraph", True)),
    Option(("--mark-code",), "mark_code",
           "Mark program code blocks with [code]...[/code]", ("flag", "mark_code", True)),
    Option(("--backquote-code-style",), "backquote_code_style",
           "Multi line code block using tri-backquote style", ("flag", "backquote_code_style", True)),
    Option(("--decode-errors",), "decode_errors",
           "What to do in case of decode errors.'ignore', 'strict' and 'replace' are acceptable "
           "values", ("input", "DECODE_ERRORS"), str),
    Option(("--open-quote",), "open_quote",
           "The character used to open quotes", ("set", "open_quote"), str),
    Option(("--close-quote",), "close_quote",
           "The character used to close quotes", ("set", "close_quote"), str),
)

#: ``--include-sup-sub`` was registered after ``--version`` and the positionals.
LAST: Tuple[Option, ...] = (
    Option(("--include-sup-sub",), "include_sup_sub",
           "Include the sup and sub tags", ("flag", "include_sup_sub", True)),
)
