"""Whose a tool is: one agent's, or nobody's."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict

from .agent import Agent

__all__ = ["Owner", "OWNER", "AgentVariant"]


class AgentVariant(Strict):
    """The one agent: a tool whose template's image's `scope` is
    `instance`. `{"agent":...}`."""

    agent: Agent


Owner = AgentVariant | Literal["template"]
"""Whose a tool is: whose its image's `scope` says. The one agent it is
for, where the `scope` is `instance`, or nobody in particular
(`"template"`), where it is `template`, every agent that has it being
served the one, of which the template has at most one. The agent is
named either way, by name or once and for all: see `Agent`. Externally
tagged on the wire, snake case: `{"agent":{"name":...}}` or
`{"agent":{"template":...,"index":...}}`, or the string `"template"`.
The civilization answers the once-and-for-all form, as `key.Owner`."""

OWNER: TypeAdapter[AgentVariant | Literal["template"]] = TypeAdapter(Owner)
