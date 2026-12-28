"""Whose a tool is: one agent's, or nobody's."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict

from .agent import Agent

__all__ = ["Owner", "OWNER", "AgentVariant"]


class AgentVariant(Strict):
    """The one agent, once and for all: a tool whose template's image's
    `scope` is `instance`. `{"agent":{...}}`."""

    agent: Agent


Owner = AgentVariant | Literal["template"]
"""Whose a tool is, as the civilization answers it: the one agent it is for,
once and for all, where its image's `scope` is `instance`; or nobody in
particular (`"template"`), where it is `template`. Externally tagged on
the wire, snake case: `{"agent":{"template":...,"index":...}}` or the
string `"template"`."""

OWNER: TypeAdapter[AgentVariant | Literal["template"]] = TypeAdapter(Owner)
