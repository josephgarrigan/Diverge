"""One exposure, as a get and a list answer it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.identity import Identity

from .door import Door

__all__ = ["Exposure"]


class Exposure(Model):
    """What one `Expose` of a tool came to: the door, the provider and
    the path it has, and either its URL or why it has none. A tool's
    exposures are its template's, in order."""

    door: Door
    """Which door."""
    provider: Identity | None = Field(default=None, exclude_if=is_none)
    """The provider it is exposed on, or would be. Absent where the
    entry names none and none qualifies."""
    path: str
    """The last part of its URL: the entry's own, or the one the civilization
    derived."""
    url: str | None = Field(default=None, exclude_if=is_none)
    """The whole URL, while the exposure is open. Absent while it is
    not."""
    closed: str | None = Field(default=None, exclude_if=is_none)
    """Why the exposure is not open, in a sentence, while it is not.
    Absent while it is."""
