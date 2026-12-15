"""One tool, as a grant lists it."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.agents import key as agents_key

__all__ = ["Key", "Owner", "OWNER", "Agent"]


class Agent(Strict):
    """The one agent, once and for all: a tool's whose template's
    image's `scope` is `instance`."""

    agent: agents_key.Key


Owner = Agent | Literal["template"]
"""Whose a listed tool is: the one agent it is for, or nobody in
particular. Externally tagged on the wire, snake case:
`{"agent":{"template":...,"index":...}}`, or the string `"template"`
(nobody in particular: a tool's whose template's image's `scope` is
`template`). An agent is named by its template and index and never by
its name, which may be given again. A tool another daemon runs has no
form here: no list names one."""

OWNER: TypeAdapter[Agent | Literal["template"]] = TypeAdapter(Owner)


class Key(Strict):
    """One tool a grant reaches, by what names it once and for all on
    the daemon that holds it: the tool template it is made from, and
    whose it is. One JSON object, `{"template":...,"owner":...}`. No
    other member validates."""

    template: str
    """The tool template, by id."""
    owner: Owner
    """Whose the tool is: see `Owner`."""
