"""Whose log a request reads."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.civilization.endpoints.accounts.reference import Reference
from diverge_sdk.civilization.reference import tool as reference_tool
from diverge_sdk.civilization.reference.agent import AgentName, AgentTemplateIndex

__all__ = [
    "Subject",
    "SUBJECT",
    "AgentByName",
    "AgentByTemplateIndex",
    "Tool",
    "Account",
]


class _AgentTag(Strict):
    type: Literal["agent"] = "agent"


class _ToolTag(Strict):
    type: Literal["tool"] = "tool"


class _AccountTag(Model):
    type: Literal["account"] = "account"


class AgentByName(AgentName, _AgentTag):
    """An agent's log, the agent by its name: see `civilization.agent_log`.
    The variant `Subject::Agent` over `reference.Agent`'s by-name form,
    `{"type":"agent","name":...}`."""


class AgentByTemplateIndex(AgentTemplateIndex, _AgentTag):
    """An agent's log, the agent by its template and its index."""


class Tool(reference_tool.Tool, _ToolTag):
    """A tool's log: see `civilization.tool_log`.
    `{"type":"tool","template":...,"owner":...}`."""


class Account(Reference, _AccountTag):
    """An account's command log, an administrator's among them: see `civilization.command_log`. Read under the
    accounts family's `logs` grant."""


Subject = Annotated[
    AgentByName | AgentByTemplateIndex | Tool | Account,
    Field(union_mode="left_to_right"),
]
"""Whose log: `type` naming the kind, and beside it the members of the
reference its family names it by: `{"type":"agent","name":"alice"}`,
`{"type":"tool","template":...,"owner":...}`,
`{"type":"account","issuer":...,"subject":...}`. Internally tagged over
references, an agent's itself one of two shapes, so that kind is one
class per shape, the tag first, as serde writes it."""

SUBJECT: TypeAdapter[AgentByName | AgentByTemplateIndex | Tool | Account] = TypeAdapter(Subject)
