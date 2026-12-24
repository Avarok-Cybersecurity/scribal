"""Typing helpers."""

from typing import Protocol


class OutCallback(Protocol):
    def __call__(self, s: str) -> None: ...
