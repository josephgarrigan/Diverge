"""Which authorizer."""

from __future__ import annotations

from typing import Literal, TypeAlias

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization import key
from diverge_sdk.civilization.key.exact.agent import Agent

__all__ = ["Admin", "Authorizer", "AUTHORIZER", "Instance", "Nothing", "Template", "tool"]

Admin: TypeAlias = Literal["admin"]
"""The string `"admin"`."""

Nothing: TypeAlias = Literal["none"]
"""The string `"none"`."""


class Instance(Strict):
    """A tool one agent owns, as an authorizer names it: of a template
    whose image's `scope` is `instance`. It must exist already."""

    template: str
    """The tool template, by id."""
    agent: Agent
    """The agent that owns the tool, once and for all."""


class Template(Strict):
    """The one tool of a template, as an authorizer names it: of one
    whose image's `scope` is `template`. It is made if there is none."""

    template: str
    """The tool template, by id."""


Authorizer = Literal["admin", "none"] | Instance | Template
"""What authorizes the requests of whoever names it: see the rules in
`authorizer`. Untagged JSON, one of four: `"admin"`, by which everything
is authorized and nothing is asked; `"none"`, by which nothing is
authorized and nothing is asked;
`{"template":...,"agent":{"template":...,"index":...}}`; and
`{"template":...}`. An object with any other member is none."""

AUTHORIZER: TypeAdapter[Literal["admin", "none"] | Instance | Template] = TypeAdapter(Authorizer)


def tool(authorizer: Authorizer) -> key.Tool | None:
    """The tool it is, once and for all; `None` for `"admin"` and
    `"none"`, which are no tool. The Rust's `Authorizer::tool`."""
    if isinstance(authorizer, Instance):
        agent = key.Agent(template=authorizer.agent.template, index=authorizer.agent.index)
        return key.Tool(template=authorizer.template, owner=key.AgentVariant(agent=agent))
    if isinstance(authorizer, Template):
        return key.Tool(template=authorizer.template, owner="template")
    return None
