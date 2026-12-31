"""One agent, by what names it once and for all."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Strict

__all__ = ["Agent"]


class Agent(Strict):
    """An agent by its template and its index, and nothing beside: the
    form that is stored, compared and hashed."""

    template: str
    """The template it was made from, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its number among all agents the civilization ever made from that
    template."""
