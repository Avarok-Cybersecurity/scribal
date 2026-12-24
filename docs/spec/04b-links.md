# 04b — Links and images

## Anchors: which `<a>` becomes a link

An `<a>` is rendered as a link only when all of these hold:

- it has an `href` attribute with a value (`<a>t</a>`, `<a name="x">`, and a bare `<a href>`
  write only their text);
- `ignore_links` is false;
- not (`skip_internal_links` and the **raw** href starts with `#`);
- not (`ignore_mailto_links` and the raw href starts with `mailto:`).

Otherwise only the content is written. A stray `</a>` writes nothing. Nested anchors nest
literally (`[[x](http://f/)](http://e/)`).

**URL.** The href is joined to `baseurl` with the semantics of `urllib.parse.urljoin`
(`baseurl=''` leaves it unchanged). Entities in attribute values are decoded first
(`?a=1&amp;b=2` → `?a=1&b=2`). Spaces and `<`, `>` are kept as they are. When
`skip_internal_links` is false and a base is set, `#f` becomes the base URL plus `#f`.

**Automatic links.** When `use_automatic_links` is true, the raw href (before joining)
starts with a scheme matching `^[a-zA-Z+]+://`, and the first text chunk of the anchor equals
the raw href exactly, the link is written as `<href>`, in every link mode and whatever the
title. If more content follows inside the same anchor, it becomes a separate link with the
same href. Markup or extra whitespace around the text prevents the automatic form. A
`mailto:` href never qualifies, because it has no `//`.

**Inline form** (`inline_links=True`): `[TEXT](URL)` or `[TEXT](URL "TITLE")`. An empty
title is left out.
- In the URL, `(` and `)` are backslash-escaped (`a(b)` → `a\(b\)`). No other escaping.
- The title is written between double quotes as it is. Inner `"` is not escaped.
- `protect_links` writes `(<URL>)` and `(<URL> "TITLE")`.
- TEXT is rendered normally: inline marks, images, `<br>` hard breaks. Whitespace inside it
  collapses within each chunk, but leading and trailing spaces inside the brackets stay
  (`<a href="http://e/"> t </a>` → `[ t ](http://e/)`). Brackets in the text are not escaped
  unless `escape_snob` is set.

**Reference form** (`inline_links=False`): `[TEXT][N]`. Definitions are written as
`   [N]: URL` (three spaces of indent) or `   [N]: URL (TITLE)`. An empty but present title
writes ` ()`. URLs in definitions are **not** paren-escaped. `protect_links` gives
`   [N]: <URL>` for anchors (not for images).
- Numbers start at 1 per `HTML2Text` instance and are never reset between `handle()` calls.
- A link reuses an existing number when both its joined URL and its title match an earlier
  link or image. Images and anchors share the numbering.
- Placement: by default all definitions come at the end of the document, after a blank line,
  each followed by a blank line. They come before the abbreviation definitions. With
  `links_each_paragraph`, the definitions collected so far are written at the next
  paragraph break after the link, so they can land inside an open blockquote or `<pre>`
  (see examples).

```text
"<a href=\"http://e.com/\" title=\"T\">t</a>"
    -> "[t](http://e.com/ \"T\")\n\n"
"<a href=\"http://e.com/a(b)\">t</a>"
    -> "[t](http://e.com/a\\(b\\))\n\n"
"<a href=\"http://e.com/a b\">t</a>"
    -> "[t](http://e.com/a b)\n\n"
"<a href=\"http://e.com/\">t</a>"  [protect_links=true]
    -> "[t](<http://e.com/>)\n\n"
"<a href=\"http://e.com/\">http://e.com/</a>"
    -> "<http://e.com/>\n\n"
"<a href=\"http://e.com/\">http://e.com/</a>"  [use_automatic_links=false]
    -> "[http://e.com/](http://e.com/)\n\n"
"<a href=\"http://e/\"><b>http://e/</b></a>"
    -> "[**http://e/**](http://e/)\n\n"
"<a href=\"http://e/\">http://e/&#x20;</a>"
    -> "<http://e/>[ ](http://e/)\n\n"
"<a href=\"mailto:x@y.z\">x@y.z</a>"
    -> "[x@y.z](mailto:x@y.z)\n\n"
"<a href=\"mailto:x@y.z\">x@y.z</a>"  [ignore_mailto_links=true]
    -> "x@y.z\n\n"
"<a href=\"#frag\">t</a>"
    -> "t\n\n"
"<a href=\"#frag\">t</a>"  [skip_internal_links=false]
    -> "[t](#frag)\n\n"
"<a href=\"\">t</a>"
    -> "[t]()\n\n"
"<a href=\"http://e.com/\"> t </a>"
    -> "[ t ](http://e.com/)\n\n"
"<a href=\"http://e.com/\">t<br>u</a>"
    -> "[t  \nu](http://e.com/)\n\n"
"<a href=\"http://e.com/\"></a>"
    -> "[](http://e.com/)\n\n"
"<a href=\"http://e.com/\">t</a>"  [ignore_links=true]
    -> "t\n\n"
"<a href=\"x.html\">t</a>"  [baseurl="http://b.com/d/p.html"]
    -> "[t](http://b.com/d/x.html)\n\n"
"<a href=\"#f\">t</a>"  [skip_internal_links=false; baseurl="http://b.com/d/p.html"]
    -> "[t](http://b.com/d/p.html#f)\n\n"
"<a href=\"x.html\">http://b.com/d/x.html</a>"  [baseurl="http://b.com/d/p.html"]
    -> "[http://b.com/d/x.html](http://b.com/d/x.html)\n\n"
"<a href=\"http://a/\">a</a> <a href=\"http://b/\" title=\"B\">b</a> <a href=\"http://a/\">c</a> <a href=\"http://a/\" title=\"X\">d</a>"  [inline_links=false]
    -> "[a][1] [b][2] [c][1] [d][3]\n\n   [1]: http://a/\n\n   [2]: http://b/ (B)\n\n   [3]: http://a/ (X)\n\n"
"<a href=\"http://e.com/a(b)\" title=\"\">t</a>"  [inline_links=false]
    -> "[t][1]\n\n   [1]: http://e.com/a(b) ()\n\n"
"<a href=\"http://e.com/\">t</a>"  [inline_links=false, protect_links=true]
    -> "[t][1]\n\n   [1]: <http://e.com/>\n\n"
"<p>p1 <a href=\"http://a/\">a</a></p><ul><li><a href=\"http://b/\">b</a></li><li>x</li></ul><p>p2 <a href=\"http://c/\">c</a></p>"  [inline_links=false]
    -> "p1 [a][1]\n\n  * [b][2]\n  * x\n\np2 [c][3]\n\n   [1]: http://a/\n\n   [2]: http://b/\n\n   [3]: http://c/\n\n"
"<p>p1 <a href=\"http://a/\">a</a></p><ul><li><a href=\"http://b/\">b</a></li><li>x</li></ul><p>p2 <a href=\"http://c/\">c</a></p>"  [inline_links=false, links_each_paragraph=true]
    -> "p1 [a][1]\n\n   [1]: http://a/\n\n  * [b][2]\n  * x\n\n   [2]: http://b/\n\np2 [c][3]\n\n   [3]: http://c/\n\n"
"<blockquote><p><a href=\"http://a/\">q</a></p><p>more</p></blockquote>after"  [inline_links=false, links_each_paragraph=true]
    -> "> [q][1]\n>\n>    [1]: http://a/\n\nmore\n\nafter\n\n"
"<abbr title=\"T\">A</abbr> <a href=\"http://a/\">l</a>"  [inline_links=false]
    -> "A [l][1]\n\n   [1]: http://a/\n\n  *[A]: T\n\n"
```

## Images

`<img>` without a `src` writes nothing in every mode. Otherwise:

- `alt` = the `alt` attribute when it is non-empty, else `default_image_alt`.
- `src` is joined to `baseurl` like hrefs.
- Mode precedence, first match wins:
  1. `ignore_images` → nothing.
  2. `images_as_html`, or `images_with_size` when the tag has `width` or `height` → raw HTML
     `<img src='SRC' width='W' height='H' alt='ALT' />`. Attributes appear in this fixed
     order, each only when present (`alt` only when non-empty after the default). Values
     are single-quoted and unescaped.
  3. `images_to_alt` → the alt text only, escaped with `escape_md` (`\ [ ] ( )`).
  4. Markdown: `![ALT](SRC)` inline, or `![ALT][N]` in reference mode. ALT is escaped with
     `escape_md`. In the inline form SRC gets its parentheses escaped and the image title is
     dropped. In reference mode the definition is `   [N]: SRC (TITLE)` when there is a
     title.
- An image inside a link nests: `[![A](i.png)](http://e.com/)`. With `images_as_html` inside a
  link, the HTML comes first and the link then has empty text (`<img src='i.png' />[](http://e.com/)`).

```text
"<img src=\"i.png\" alt=\"A\">"
    -> "![A](i.png)\n\n"
"<img src=\"i.png\">"  [default_image_alt="IMG"]
    -> "![IMG](i.png)\n\n"
"<img alt=\"A\">"
    -> "\n\n"
"<img src=\"i.png\" alt=\"a [b] c\">"
    -> "![a \\[b\\] c](i.png)\n\n"
"<img src=\"i(1).png\" alt=\"A\">"
    -> "![A](i\\(1\\).png)\n\n"
"<img src=\"i.png\" alt=\"A\" title=\"T\">"  [inline_links=false]
    -> "![A][1]\n\n   [1]: i.png (T)\n\n"
"<img src=\"i.png\" alt=\"A\" width=\"10\" height=\"20\">"  [images_with_size=true]
    -> "<img src='i.png' width='10' height='20' alt='A' />\n\n"
"<img src=\"i.png\" alt=\"A\">"  [images_with_size=true]
    -> "![A](i.png)\n\n"
"<img src=\"i.png\" height=\"2\" width=\"1\" alt=\"a\">"  [images_as_html=true]
    -> "<img src='i.png' width='1' height='2' alt='a' />\n\n"
"<img src=\"i.png\">"  [images_as_html=true, default_image_alt="IMG"]
    -> "<img src='i.png' alt='IMG' />\n\n"
"<img src=\"i.png\" alt=\"a [b] c\">"  [images_to_alt=true]
    -> "a \\[b\\] c\n\n"
"<img src=\"i.png\" alt=\"x\">"  [images_to_alt=true, images_as_html=true]
    -> "<img src='i.png' alt='x' />\n\n"
"<img src=\"i.png\" alt=\"x\">"  [ignore_images=true, images_as_html=true]
    -> "\n\n"
"<a href=\"http://e.com/\"><img src=\"i.png\" alt=\"A\"></a>"
    -> "[![A](i.png)](http://e.com/)\n\n"
"<a href=\"http://e.com/\"><img src=\"i.png\"></a>"  [images_as_html=true]
    -> "<img src='i.png' />[](http://e.com/)\n\n"
"<a href=\"http://e.com/\"><img src=\"i.png\" alt=\"A\"></a>"  [ignore_images=true]
    -> "[](http://e.com/)\n\n"
"<img src=\"i.png\" alt=\"x\"> <a href=\"i.png\">l</a>"  [inline_links=false]
    -> "![x][1] [l][1]\n\n   [1]: i.png\n\n"
"<img src=\"i.png\" alt=\"A\">"  [baseurl="http://b.com/d/p.html"]
    -> "![A](http://b.com/d/i.png)\n\n"
```
