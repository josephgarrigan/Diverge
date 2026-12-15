"""Whom a request is made of."""

from __future__ import annotations

from typing import Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict, is_empty
from diverge_sdk.daemon.agent_log.identity import Identity
from diverge_sdk.daemon.reference.agent import Agent
from diverge_sdk.daemon.reference.tool import Tool

__all__ = ["To", "TO", "Only", "OnlyVariant"]


class Only(Strict):
    """The accounts, agents and tools a request is made of, each named by
    itself or by a tag. The rules:

    1. **Any of them.** A party is addressed where any member names it:
       by itself, or by a tag it carries.
    2. **A kind's tags are that kind's.** `account_tags` name accounts
       and nothing else, `agent_tags` agents, `tool_tags` tools: a tag an
       account and a tool both carry addresses each only through its own
       member.
    3. **A tag names every record that carries it**, those that come to
       carry it after the create included, for as long as the request is
       pending.
    4. **Narrowed by reach, never refused for it.** What is named and the
       caller's `request` grant for its kind does not reach is not
       addressed, and neither is a name that names nothing. A request
       that addresses nobody at all (every member empty included) is
       refused: see `create`.

    Every member may be left out, and is then empty."""

    accounts: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """Accounts, each by its identity."""
    account_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every account that carries any of these tags."""
    agents: list[Agent] = Field(default_factory=list[Agent], exclude_if=is_empty)
    """Agents, each by its name, or its template and index."""
    agent_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every agent that carries any of these tags."""
    tools: list[Tool] = Field(default_factory=list[Tool], exclude_if=is_empty)
    """Tools, each by its template and its owner. Another daemon's tool
    is asked nothing, and one named here is not addressed."""
    tool_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every tool that carries any of these tags."""


class OnlyVariant(Strict):
    """The accounts, agents and tools named: see `Only`."""

    only: Only


To = Literal["all"] | OnlyVariant
"""Whom a request is made of. Snake case on the wire: the string
`"all"`, every account, every agent and every tool the caller's
`request` grants reach, and no other; or `{"only": {...}}`."""

TO: TypeAdapter[Literal["all"] | OnlyVariant] = TypeAdapter(To)
