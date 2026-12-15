"""What a link is to."""

from __future__ import annotations

from dataclasses import dataclass

from diverge_sdk.daemon.reference.remote import Remote
from diverge_sdk.shared.identity import Identity

from .tab import Tab

__all__ = [
    "Target",
    "Agent",
    "Account",
    "AgentVariant",
    "Tool",
    "RemoteTool",
]


@dataclass(frozen=True)
class Agent:
    """An agent, once and for all: its template and its index."""

    template: str
    """The template the agent was made from, by id."""
    index: int
    """Its number among the agents ever made from that template."""


@dataclass(frozen=True)
class Account:
    """An account, by its identity."""

    identity: Identity

    def family(self) -> str:
        """The family's word, as a link writes it."""
        return "accounts"

    def has(self, tab: Tab) -> bool:
        """Whether a thing of this kind has the tab: rule 4."""
        return tab == "logs"


@dataclass(frozen=True)
class AgentVariant:
    """An agent. The Rust's `Target::Agent`."""

    agent: Agent

    def family(self) -> str:
        """The family's word, as a link writes it."""
        return "agents"

    def has(self, tab: Tab) -> bool:
        """Whether a thing of this kind has the tab: rule 4."""
        return tab != "frontend"


@dataclass(frozen=True)
class Tool:
    """A tool of the daemon the link is read against, by its template
    and whose it is."""

    template: str
    """The tool template, by id."""
    agent: Agent | None
    """The one agent it is for, where its image's scope is `instance`;
    `None` where it is `template`."""

    def family(self) -> str:
        """The family's word, as a link writes it."""
        return "tools"

    def has(self, tab: Tab) -> bool:
        """Whether a thing of this kind has the tab: rule 4."""
        return True


@dataclass(frozen=True)
class RemoteTool:
    """Another daemon's tool, which an agent of the daemon the link is
    read against lists."""

    template: str
    """The tool template, by id."""
    remote: Remote
    """Where the tool is: the daemon, by the ID of the record the daemon
    the link is read against keeps of it, the way beyond it, and the
    agent it is for there, as the listing names it."""

    def family(self) -> str:
        """The family's word, as a link writes it."""
        return "remote-tools"

    def has(self, tab: Tab) -> bool:
        """Whether a thing of this kind has the tab: rule 4."""
        return tab == "logs"


Target = Account | AgentVariant | Tool | RemoteTool
"""The thing a link is to, named once and for all: rule 3 of `link`.
Each variant has the Rust's `family()` and `has(tab)`: whether a thing of
this kind has the tab. Whether this one does is found when the link is
pressed."""
