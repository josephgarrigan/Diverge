"""Whose a tool is, by what names it once and for all."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict

from .agent import Agent

__all__ = ["Owner", "OWNER", "AgentVariant"]


class AgentVariant(Strict):
    """The one agent, once and for all: `{"agent":{...}}`."""

    agent: Agent


Owner = AgentVariant | Literal["template"]
"""Whose a tool is: one agent's,
`{"agent":{"template":...,"index":...}}`, or nobody's in particular, the
string `"template"`."""

OWNER: TypeAdapter[AgentVariant | Literal["template"]] = TypeAdapter(Owner)
