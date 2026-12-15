"""A link, written and read."""

from __future__ import annotations

from dataclasses import dataclass

from diverge_sdk.daemon.endpoints.daemons.id import DaemonIdError, parse as parse_daemon_id
from diverge_sdk.daemon.reference.agent import Agent as ReferenceAgent, AgentName, AgentTemplateIndex
from diverge_sdk.daemon.reference.remote import Remote
from diverge_sdk.shared.identity import Identity

from .error import LinkError
from .part import index, read, write
from .tab import Tab, named
from .target import Account, Agent, AgentVariant, RemoteTool, Target, Tool

__all__ = ["Link", "PREFIX"]

PREFIX = "diverge://"
"""The scheme and what follows it: what every link begins with."""


@dataclass(frozen=True)
class Link:
    """One tab of one thing: see `link` for the rules. `str(link)`
    writes the one spelling a link has, and `Link.from_str` reads it."""

    target: Target
    """The thing."""
    tab: Tab
    """The tab of it."""

    @staticmethod
    def new(target: Target, tab: Tab) -> Link | None:
        """The link to the tab of the thing, or `None` where a thing of
        that kind has no such tab: rule 4."""
        return Link(target, tab) if target.has(tab) else None

    def __str__(self) -> str:
        target = self.target
        if isinstance(target, Account):
            named_parts = [write(target.identity.issuer), write(target.identity.subject)]
        elif isinstance(target, AgentVariant):
            named_parts = [write(target.agent.template), str(target.agent.index)]
        elif isinstance(target, Tool):
            named_parts = [write(target.template)]
            if target.agent is not None:
                named_parts += [write(target.agent.template), str(target.agent.index)]
        else:
            remote = target.remote
            named_parts = [write(target.template), ".".join([remote.daemon, *remote.route])]
            if isinstance(remote.agent, AgentName):
                named_parts += [write(remote.agent.name)]
            elif isinstance(remote.agent, AgentTemplateIndex):
                named_parts += [write(remote.agent.template), str(remote.agent.index)]
        return PREFIX + "/".join([target.family(), *named_parts, self.tab])

    @staticmethod
    def from_str(written: str) -> Link:
        """The link `written` is, or the `LinkError` of the rule it does
        not keep. The Rust's `FromStr`."""
        if not written.startswith(PREFIX):
            raise LinkError("scheme")
        rest = written[len(PREFIX) :]
        parts = rest.split("/")
        if len(parts) < 2:
            raise LinkError("family", rest)
        family, parts_named, tab_word = parts[0], parts[1:-1], parts[-1]
        target: Target
        if family == "accounts":
            if len(parts_named) != 2:
                raise LinkError("parts", family)
            target = Account(Identity(issuer=read(parts_named[0]), subject=read(parts_named[1])))
        elif family == "agents":
            if len(parts_named) != 2:
                raise LinkError("parts", family)
            target = AgentVariant(Agent(template=read(parts_named[0]), index=index(parts_named[1])))
        elif family == "tools":
            if len(parts_named) == 1:
                agent = None
            elif len(parts_named) == 3:
                agent = Agent(template=read(parts_named[1]), index=index(parts_named[2]))
            else:
                raise LinkError("parts", family)
            target = Tool(template=read(parts_named[0]), agent=agent)
        elif family == "remote-tools":
            owner: ReferenceAgent | None
            if len(parts_named) == 2:
                owner = None
            elif len(parts_named) == 3:
                owner = AgentName(name=read(parts_named[2]))
            elif len(parts_named) == 4:
                owner = AgentTemplateIndex(template=read(parts_named[2]), index=index(parts_named[3]))
            else:
                raise LinkError("parts", family)
            way = parts_named[1]
            hops = way.split(".")
            try:
                for hop in hops:
                    parse_daemon_id(hop)
            except DaemonIdError:
                raise LinkError("daemon", way) from None
            target = RemoteTool(
                template=read(parts_named[0]),
                remote=Remote(daemon=hops[0], route=hops[1:], agent=owner),
            )
        else:
            raise LinkError("family", family)
        tab = named(tab_word)
        if tab is None:
            raise LinkError("tab", tab_word)
        if not target.has(tab):
            raise LinkError("no_such_tab", family, tab)
        return Link(target, tab)
