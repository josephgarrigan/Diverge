"""Whose a tool is: one agent's, nobody's, or another daemon's."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.daemon.reference.remote import Remote

from .agent import Agent

__all__ = ["Owner", "OWNER", "AgentVariant", "Daemon"]


class AgentVariant(Strict):
    """The one agent, once and for all: a tool whose template's image's
    `scope` is `instance`. `{"agent":{...}}`."""

    agent: Agent


class Daemon(Strict):
    """Another daemon: see `Remote`. `{"daemon":{"daemon":...}}`."""

    daemon: Remote


Owner = AgentVariant | Literal["template"] | Daemon
"""Whose a tool is, as the daemon answers it: the one agent it is for,
once and for all, where its image's `scope` is `instance`; nobody in
particular (`"template"`), where it is `template`; or another daemon,
for a tool that daemon runs, as the request that listed it named it,
since what names an agent on another daemon is that daemon's to say.
Externally tagged on the wire, snake case:
`{"agent":{"template":...,"index":...}}`, the string `"template"`, or
`{"daemon":{"daemon":...}}`."""

OWNER: TypeAdapter[AgentVariant | Literal["template"] | Daemon] = TypeAdapter(Owner)
