"""One tool, by what names it once and for all."""

from __future__ import annotations

from diverge_sdk._model import Strict

from .owner import Owner

__all__ = ["Tool"]


class Tool(Strict):
    """A tool by its template and whose it is, and nothing beside."""

    template: str
    """The tool template it was made from, by id."""
    owner: Owner
    """Whose it is."""
