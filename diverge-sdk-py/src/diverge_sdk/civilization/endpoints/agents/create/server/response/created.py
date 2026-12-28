"""The agent, made."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict, is_none

__all__ = ["Created"]


class Created(Strict):
    """The agent exists: what names it. Its template and its index name it
    once and for all; its name, while it keeps it."""

    name: str | None = Field(default=None, exclude_if=is_none)
    """The name the request gave it; absent when the request gave none."""
    template: str
    """The template it was made from, by id: the one the request named."""
    index: int
    """Its number among every agent the civilization made from that
    template."""
