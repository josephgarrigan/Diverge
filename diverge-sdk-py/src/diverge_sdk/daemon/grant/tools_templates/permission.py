"""One grant's worth over tool templates."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission.within import Within
from diverge_sdk.shared.permission.tools_templates.attach import Attach
from diverge_sdk.shared.permission.tools_templates.make import Make
from diverge_sdk.shared.permission.tools_templates.over import Over
from diverge_sdk.daemon.endpoints.agents.list.client.request.filter import Filter as AgentsFilter
from diverge_sdk.daemon.endpoints.tools.templates.list.client.request.filter import Filter

__all__ = ["Permission", "PERMISSION", "OverVariant", "AttachVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over tool templates that exist: the `Over` actions held, reaching
    every one of them, or only those the `Filter` lets through, read as a
    test."""

    actions: list[Over]
    """The actions."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""


class AttachVariant(Strict):
    """Giving agents tools, and taking them: the `Attach` actions held,
    the templates they reach and the agents they reach,
    `{"actions":["attach","detach"],"within":...,"agents":...}`. What an
    `agents.edit` of an agent's `tools` is judged by. The rules:

    1. **One grant carries both reaches.** A tool is added to an agent,
       or taken from it, only where one grant holds the action and
       reaches both the tool's template and the agent. Grants only add,
       but never across this pair: one grant reaching the template and
       another reaching the agent allow nothing together.
    2. **It is the whole of what the edit takes.** No `edit` over the
       agent is asked for a change of its `tools`, and no other grant
       over the template. A patch that changes anything else of the
       agent takes `edit` over it for that, as before.
    3. **Another daemon's tool has no template here.** It is reached
       where `within` is `"any"`, or a filter that names its template's
       id among its `ids` and nothing else: a filter of tags, creators or
       dates reaches none. Listing one takes `relay` over the daemon's
       record as well, as any request served on another daemon does."""

    actions: list[Attach]
    """`attach`, `detach`, or both."""
    within: Within[Filter]
    """The templates: `"any"`, or the filter as a test."""
    agents: Within[AgentsFilter]
    """The agents: `"any"`, or the agents' list filter as a test."""


class TagsVariant(Strict):
    """Tagging tool templates: putting tags on, taking them off, or both,
    reaching every one or only those the `Filter` lets through, and
    touching any tag or only the ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""
    tags: Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[list[Make] | OverVariant | AttachVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over tool templates allows, in one of four shapes told
apart on the wire by their very form, as `grant` states them: a bare
array of `Make` actions; an object of `Over` actions and how far they
reach; an object of `Attach` actions, the templates they reach and the
agents they reach; or an object of tagging actions, how far they reach,
and which tags. An object that is none of these (an action of one shape
among another's, a member missing) does not validate. The shapes are
tried in this order, as serde tries them."""

PERMISSION: TypeAdapter[list[Make] | OverVariant | AttachVariant | TagsVariant] = TypeAdapter(Permission)
