"""A small HTML grammar for differential tests: random documents and random settings."""

import random
from typing import Any, Dict

TAGS = [
    "p", "div", "span", "b", "strong", "i", "em", "u", "del", "s", "strike", "code", "tt", "kbd",
    "pre", "blockquote", "q", "sup", "sub", "abbr", "acronym", "a", "img", "br", "hr", "h1", "h2",
    "h3", "h6", "ul", "ol", "li", "dl", "dt", "dd", "table", "thead", "tbody", "tr", "td", "th",
    "caption", "style", "script", "head", "title", "body", "font", "center", "section", "x",
    "textarea", "xmp", "iframe", "noembed", "noframes",
]
VOID = {"br", "hr", "img"}
WORDS = [
    "a", "word", "Hello", "x_y", "a*b", "1.", "+", "-", "--", "#", "[t]", "(p)", "`c`", "\\",
    "中文", "é", "  ", "\n", "\t", "http://e.com/", "mailto:a@b.c", ">q", "!", "*", "_", "1. x",
    "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor",
]
# Markup that real documents carry around the elements.
EXTRAS = ["<!-- c -->", "<!DOCTYPE html>", "<![CDATA[x]]>", "<?php x ?>", "<BR/>", "<P>", "</P>",
          "<B>Up</B>", "<br/>", "<hr />", "<meta charset=utf-8>", "<!--x", "<a href=\"http://e.com/?a=1&amp;b=2\">q</a>",
          "<img src='q.png' alt='a &amp; b'>", "&nbsp;&nbsp;", "\r\n", "</' + 'script>",
          # Markup the CPython html.parser revisions read differently.
          "<![if x]>", "<![CDATA[a] ]>b]]>", "<!-->", "<!--->", "<!--x--!>", "--!>", "<plaintext>",
          "<a href='x&ampy=1'>q</a>", "<a href='&notit; &amp=1'>q</a>", "<a b= 'x>", "&#12a;",
          "<a href=\"x\",b>q</a>", "<p\tclass=b\x0b>", "</p\x0c>", "<title>t &copy x</title>"]
# What a document may end with: markup or a reference the input stops inside.
TAILS = ["<!--x", "<!--x--", "</", "<a", "</b", "<a href='x", "&#65", "&#x4", "&amp", "&",
         "<![CDATA[x", "<!DOCTYPE", "<?p", "<", "&#x1F600", "&#1a"]
ENTITIES = ["&amp;", "&lt;", "&gt;", "&nbsp;", "&copy;", "&eacute;", "&mdash;", "&#233;", "&#x41;",
            "&#128;", "&#0;", "&bogus;", "&rsquo;", "&lrm;", "&amp", "&#65", "&"]
ATTRS = {
    "a": [("href", ["http://e.com/x", "/rel", "#frag", "mailto:a@b.c", "", "http://e.com/(p)", "x y"]),
          ("title", ["T", "a \"q\"", ""])],
    "img": [("src", ["i.png", "http://e.com/i.png", "", "a b.png"]), ("alt", ["alt", "", "a[b]"]),
            ("width", ["3", ""]), ("height", ["4"])],
    "ol": [("start", ["3", "x", "-1", " 2 "])],
    "abbr": [("title", ["Ab", ""])],
    "td": [("colspan", ["2"])],
    "*": [("class", ["b", "i", "m", "l1", "h"]),
          ("style", ["font-weight:bold", "font-style:italic", "margin-left:36pt", "height:10pt",
                     "text-decoration:line-through", "font-family:courier new",
                     "margin-left:72pt", "list-style-type:disc", "list-style-type:decimal",
                     "font-weight:normal;font-style:italic", "text-decoration:underline"])],
}
# Children a structured parent mostly gets, so lists and tables look like real documents.
CHILDREN = {"ul": "li", "ol": "li", "table": "tr", "thead": "tr", "tbody": "tr", "tr": "td",
            "dl": "dt"}
GDOC_STYLE = ("<style>.b{font-weight:700}.i{font-style:italic}.m{font-family:courier new}"
              ".l1{margin-left:36pt}.h{height:11pt}</style>")
BOOLS = [
    "unicode_snob", "escape_snob", "links_each_paragraph", "inline_links", "protect_links",
    "wrap_links", "wrap_list_items", "wrap_tables", "google_doc", "single_line_break",
    "use_automatic_links", "hide_strikethrough", "mark_code", "backquote_code_style",
    "pad_tables", "include_sup_sub", "ignore_links", "ignore_mailto_links", "ignore_images",
    "images_as_html", "images_to_alt", "images_with_size", "ignore_emphasis", "bypass_tables",
    "ignore_tables", "skip_internal_links",
]


def attrs_for(rng: random.Random, tag: str) -> str:
    out = []
    for name, values in ATTRS.get(tag, []) + ATTRS["*"]:
        if rng.random() < (0.7 if name not in ("class", "style") else 0.1):
            value = rng.choice(values)
            out.append(f' {name}="{value}"' if rng.random() < 0.9 else f" {name}={value or 'v'}")
    return "".join(out)


def node(rng: random.Random, depth: int) -> str:
    r = rng.random()
    if depth <= 0 or r < 0.35:
        pick = rng.random()
        if pick < 0.05:
            return rng.choice(EXTRAS)
        return rng.choice(WORDS) if pick < 0.8 else rng.choice(ENTITIES)
    tag = rng.choice(TAGS)
    open_tag = f"<{tag}{attrs_for(rng, tag)}>"
    if tag in VOID:
        return open_tag
    kids = []
    for _ in range(rng.randint(0, 4)):
        child = CHILDREN.get(tag)
        if child and rng.random() < 0.75 and depth > 1:
            kids.append(f"<{child}>" + "".join(node(rng, depth - 2) for _ in range(rng.randint(1, 3)))
                        + (f"</{child}>" if rng.random() < 0.8 else ""))
        else:
            kids.append(node(rng, depth - 1))
    body = "".join(kids)
    close = f"</{tag}>" if rng.random() < 0.92 else ""
    return open_tag + body + close


def document(rng: random.Random) -> str:
    long_doc = rng.random() < 0.2
    count = rng.randint(6, 20) if long_doc else rng.randint(1, 6)
    parts = [node(rng, rng.randint(1, 7 if long_doc else 5)) for _ in range(count)]
    if rng.random() < 0.1:
        parts.insert(0, GDOC_STYLE)
    if rng.random() < 0.05:
        parts.append(rng.choice(TAILS))
    return "".join(parts)


def settings(rng: random.Random) -> Dict[str, Any]:
    chosen: Dict[str, Any] = {}
    for name in BOOLS:
        if rng.random() < 0.12:
            chosen[name] = rng.random() < 0.5
    if rng.random() < 0.15:
        chosen["ul_item_mark"] = rng.choice(["-", "+"])
    if rng.random() < 0.15:
        chosen["emphasis_mark"], chosen["strong_mark"] = "*", "__"
    if rng.random() < 0.1:
        chosen["default_image_alt"] = "Img"
    if rng.random() < 0.1:
        chosen["open_quote"], chosen["close_quote"] = "«", "»"
    if rng.random() < 0.1:
        chosen["baseurl"] = rng.choice(["http://base.com/dir/", "http://b/x?q#f"])
    return chosen


def width(rng: random.Random) -> int:
    return rng.choice([78, 78, 0, 1, 10, 20, 40, 100])
