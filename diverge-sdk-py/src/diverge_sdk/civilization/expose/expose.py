"""One exposure, as a tool template names it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict, is_none
from diverge_sdk.shared.identity import Identity

from .door import Door

__all__ = ["Expose"]


class Expose(Strict):
    """One door of a tool, to be reached at a public URL: see `expose`.

    `{"door":"frontend"}`,
    `{"door":"api","provider":{"issuer":...,"subject":...},"path":"bot"}`."""

    door: Door
    """Which door: one the image's document states. No agent is given a
    tool whose template exposes a door its image does not state, by rule
    10 of `expose`."""
    provider: Identity | None = Field(default=None, exclude_if=is_none)
    """The provider that serves the URL, by its identity, as the civilization
    knows it. Absent, the civilization chooses, by rule 2 of `expose`."""
    path: str | None = Field(default=None, exclude_if=is_none)
    """The last part of the URL, one the provider's expose path rule
    allows. Named only where the image's scope is `template`. Absent, the
    civilization derives it. Both are rule 3 of `expose`."""
