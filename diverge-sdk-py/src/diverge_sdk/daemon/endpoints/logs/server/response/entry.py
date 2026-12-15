"""One entry of a log, in its subject's kind."""

from __future__ import annotations

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.daemon.agent_log import item_wrapper as agent_log
from diverge_sdk.daemon.command_log import item_wrapper as command_log
from diverge_sdk.daemon.tool_log import item_wrapper as tool_log

__all__ = [
    "Entry",
    "ENTRY",
    "Agent",
    "Tool",
    "Account",
    "Admin",
]


class Agent(Strict):
    """An agent's."""

    agent: agent_log.ItemWrapper


class Tool(Strict):
    """A tool's."""

    tool: tool_log.ItemWrapper


class Account(Strict):
    """An account's."""

    account: command_log.ItemWrapper


class Admin(Strict):
    """An administrator's."""

    admin: command_log.ItemWrapper


Entry = Agent | Tool | Account | Admin
"""One entry of the log read: one member, naming the subject's kind,
over the entry as that kind's book keeps it. Every entry of one read is
of the kind its `Subject` named."""

ENTRY: TypeAdapter[Agent | Tool | Account | Admin] = TypeAdapter(Entry)
