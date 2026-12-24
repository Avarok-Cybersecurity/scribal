"""The libraries under test, each as a function from (html, settings) to Markdown text.

html2text and scribal honour the workload's settings. markdownify and html-to-markdown have
no equivalent of most of them and always run with their own defaults."""

from importlib import import_module
from importlib.metadata import version
from typing import Any, Callable, Dict, NamedTuple

Convert = Callable[[str, Dict[str, Any]], str]


class Contender(NamedTuple):
    id: str
    version: str
    convert: Convert


def _html2text_like(module_name: str) -> Convert:
    module = import_module(module_name)

    def convert(html: str, settings: Dict[str, Any]) -> str:
        h = module.HTML2Text()
        for name, value in settings.items():
            setattr(h, name, value)
        return h.handle(html)

    return convert


def _markdownify() -> Convert:
    from markdownify import markdownify

    return lambda html, _settings: markdownify(html)


def _html_to_markdown() -> Convert:
    from html_to_markdown import convert

    return lambda html, _settings: convert(html).content


#: The PyPI distribution each contender is installed as, for its version.
DISTRIBUTIONS: Dict[str, str] = {
    "scribal": "scribal-md",
    "html2text": "html2text",
    "markdownify": "markdownify",
    "html-to-markdown": "html-to-markdown",
}

FACTORIES: Dict[str, Callable[[], Convert]] = {
    "scribal": lambda: _html2text_like("scribal"),
    "html2text": lambda: _html2text_like("html2text"),
    "markdownify": _markdownify,
    "html-to-markdown": _html_to_markdown,
}


def load(contender_id: str) -> Contender:
    if contender_id not in FACTORIES:
        raise SystemExit(f"unknown contender {contender_id!r}")
    return Contender(contender_id, version(DISTRIBUTIONS[contender_id]), FACTORIES[contender_id]())
