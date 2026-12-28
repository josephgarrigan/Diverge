"""One agent, once and for all."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none

__all__ = ["Agent"]


class Agent(Model):
    """One agent of the caller's, by its template and its index, with
    its name beside when it has one."""

    template: str
    """The template it was made from, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its number among all agents the civilization ever made from that
    template, as its list item carries it."""
    name: str | None = Field(default=None, exclude_if=is_none)
    """Its name, as its create gave it, if it gave one. Absent when it
    has none."""
