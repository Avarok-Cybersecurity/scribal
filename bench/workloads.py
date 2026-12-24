"""The benchmark workloads. Each is a list of HTML documents plus the settings html2text and
scribal convert them with. The Wikipedia pages are fetched at bench time by pinned revision
and checked against a recorded size and SHA-256; nothing fetched is committed. If Wikipedia
re-renders a revision, the check fails and the pins in bench/wiki.json must be renewed."""

import hashlib
import json
import random
import urllib.request
from pathlib import Path
from typing import Any, Callable, Dict, List, NamedTuple

HERE = Path(__file__).resolve().parent
USER_AGENT = "scribal-bench/0.1 (https://github.com/Avarok-Cybersecurity/scribal)"
WORDS = ("the of and a to in is was for on that by with as at from his her it an were are "
         "which this be or has had not but also its first after new one two time state "
         "government history city war university system company world national").split()


class Workload(NamedTuple):
    docs: List[str]
    settings: Dict[str, Any]
    note: str


def wiki_url(page: Dict[str, Any]) -> str:
    """The article HTML of one pinned revision. Unlike the full page view, this carries no
    per-request ids, so its bytes stay the same from one fetch to the next."""
    return f"https://en.wikipedia.org/w/rest.php/v1/revision/{page['oldid']}/html"


def wiki_pages() -> List[Dict[str, Any]]:
    return json.loads((HERE / "wiki.json").read_text(encoding="utf-8"))


def fetch_wiki(cache: Path) -> List[str]:
    """Download (or reuse from `cache`) every pinned page; fail on any checksum mismatch."""
    cache.mkdir(parents=True, exist_ok=True)
    docs = []
    for page in wiki_pages():
        path = cache / f"{page['oldid']}.html"
        if not path.exists():
            request = urllib.request.Request(wiki_url(page), headers={"User-Agent": USER_AGENT})
            with urllib.request.urlopen(request, timeout=60) as response:
                path.write_bytes(response.read())
        body = path.read_bytes()
        digest = hashlib.sha256(body).hexdigest()
        if digest != page["sha256"] or len(body) != page["bytes"]:
            raise SystemExit(
                f"{wiki_url(page)}: got {len(body)} bytes, sha256 {digest}; bench/wiki.json pins "
                f"{page['bytes']} bytes, {page['sha256']}. Delete {path} to refetch, or re-pin."
            )
        docs.append(body.decode("utf-8"))
    return docs


def sentence(rng: random.Random) -> str:
    words = [rng.choice(WORDS) for _ in range(rng.randint(8, 24))]
    if rng.random() < 0.3:
        i = rng.randrange(len(words))
        words[i] = rng.choice(["<b>%s</b>", "<em>%s</em>", "<code>%s</code>"]) % words[i]
    if rng.random() < 0.2:
        i = rng.randrange(len(words))
        words[i] = f'<a href="https://example.com/{rng.randint(1, 999)}">{words[i]}</a>'
    return " ".join(words).capitalize() + "."


def text_document(target_bytes: int) -> str:
    """A text-heavy article: headings, long paragraphs, some lists and quotes."""
    rng = random.Random(20251215)
    parts = ["<html><head><title>Article</title></head><body>"]
    size = 0
    while size < target_bytes:
        block = rng.random()
        if block < 0.08:
            html = f"<h2>{sentence(rng)}</h2>"
        elif block < 0.16:
            html = "<ul>" + "".join(f"<li>{sentence(rng)}</li>" for _ in range(4)) + "</ul>"
        elif block < 0.2:
            html = f"<blockquote><p>{sentence(rng)}</p></blockquote>"
        else:
            html = "<p>" + " ".join(sentence(rng) for _ in range(rng.randint(3, 8))) + "</p>"
        parts.append(html + "\n")
        size += len(html) + 1
    parts.append("</body></html>")
    return "".join(parts)


def fragments(count: int) -> List[str]:
    """Many small snippets, as from a crawler converting one element at a time."""
    rng = random.Random(7)
    shapes: List[Callable[[], str]] = [
        lambda: f"<p>{sentence(rng)}</p>",
        lambda: f"<li><a href='/item/{rng.randint(1, 99)}'>{rng.choice(WORDS)}</a></li>",
        lambda: f"<h3>{rng.choice(WORDS).title()}</h3><p>{sentence(rng)}</p>",
        lambda: f"<td>{rng.randint(1, 9999)}</td><td><em>{rng.choice(WORDS)}</em></td>",
    ]
    return [rng.choice(shapes)() for _ in range(count)]


def reference_links(count: int) -> str:
    """`count` links in paragraphs of 50; every fourth repeats an earlier URL."""
    rng = random.Random(11)
    anchors = []
    for i in range(count):
        target = rng.randrange(i) if i and i % 4 == 0 else i
        anchors.append(f'<a href="https://example.com/page/{target}">link {i}</a>')
    paragraphs = [" ".join(anchors[i:i + 50]) for i in range(0, count, 50)]
    return "<html><body>" + "".join(f"<p>{p}</p>" for p in paragraphs) + "</body></html>"


def load(name: str, cache: Path) -> Workload:
    if name == "wikipedia":
        return Workload(fetch_wiki(cache), {}, "4 Wikipedia articles at pinned revisions")
    if name == "text":
        return Workload([text_document(2_000_000)], {}, "one generated 2 MB text-heavy article")
    if name == "fragments":
        return Workload(fragments(20_000), {}, "20,000 small fragments, one call each")
    if name == "refs":
        return Workload([reference_links(20_000)], {"inline_links": False},
                        "20,000 links as reference-style links (html2text and scribal)")
    raise SystemExit(f"unknown workload {name!r}")


NAMES = ("wikipedia", "text", "fragments", "refs")
