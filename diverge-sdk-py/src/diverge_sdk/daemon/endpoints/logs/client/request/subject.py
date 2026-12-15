"""Whose log a request reads."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.daemon.endpoints.accounts.reference import Reference
from diverge_sdk.daemon.reference import tool as reference_tool
from diverge_sdk.daemon.reference.agent import AgentName, AgentTemplateIndex
from diverge_sdk.shared.identity import Identity

__all__ = [
    "Subject",
    "SUBJECT",
    "AgentByName",
    "AgentByTemplateIndex",
    "Tool",
    "Account",
    "Admin",
]


class _AgentTag(Strict):
    type: Literal["agent"] = "agent"


class _ToolTag(Strict):
    type: Literal["tool"] = "tool"


class _AccountTag(Model):
    type: Literal["account"] = "account"


class _AdminTag(Model):
    type: Literal["admin"] = "admin"


class AgentByName(AgentName, _AgentTag):
    """An agent's log, the agent by its name: see `daemon.agent_log`.
    The variant `Subject::Agent` over `reference.Agent`'s by-name form,
    `{"type":"agent","name":...}`."""


class AgentByTemplateIndex(AgentTemplateIndex, _AgentTag):
    """An agent's log, the agent by its template and its index."""


class Tool(reference_tool.Tool, _ToolTag):
    """A tool's log: see `daemon.tool_log`. Another daemon's tool, which
    an agent here lists, has one too: every call and read this daemon
    routed into it. `{"type":"tool","template":...,"owner":...}`."""


class Account(Reference, _AccountTag):
    """An account's command log: see `daemon.command_log`. Read under the
    accounts family's `logs` grant."""


class Admin(Identity, _AdminTag):
    """An administrator's command log, by the identity the daemon's
    configuration names: see `daemon.command_log`. Read by administrators
    alone."""


Subject = Annotated[
    AgentByName | AgentByTemplateIndex | Tool | Account | Admin,
    Field(union_mode="left_to_right"),
]
"""Whose log: `type` naming the kind, and beside it the members of the
reference its family names it by: `{"type":"agent","name":"alice"}`,
`{"type":"tool","template":...,"owner":...}`,
`{"type":"account","issuer":...,"subject":...}`. Internally tagged over
references, an agent's itself one of two shapes, so that kind is one
class per shape, the tag first, as serde writes it."""

SUBJECT: TypeAdapter[AgentByName | AgentByTemplateIndex | Tool | Account | Admin] = TypeAdapter(Subject)
