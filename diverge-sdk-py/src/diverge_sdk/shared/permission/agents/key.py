"""One agent, as a grant lists it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Strict

__all__ = ["Key"]


class Key(Strict):
    """One agent a grant reaches, by what names it once and for all on
    the civilization that holds it: the template it was made from and its
    number among every agent that civilization ever made from that template.
    The pair is given to nothing else ever, so a listed agent that is
    deleted is reached by nothing after. No name is carried: a name is
    optional and may be given again, and a grant must not come to reach
    another agent by one being renamed. No other member validates."""

    template: str
    """The template the agent was made from, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The agent's number among all agents the civilization ever made from
    that template."""
