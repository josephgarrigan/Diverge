"""One grant's worth over tool templates."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.agents import within as agents_within
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission import within as shared_within

from .attach import Attach
from .make import Make
from .over import Over
from .within import Within

__all__ = ["Permission", "PERMISSION", "OverVariant", "AttachVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over tool templates that exist: the `Over` actions held, reaching
    every one of them, the templates of the tools the agent has, the ones
    listed, or only those the `Tags` let through, read as a test."""

    actions: list[Over]
    """The actions."""
    within: Within
    """How far: `"any"`, `"attached"`, the tool templates listed, or the
    tags as a test."""


class AttachVariant(Strict):
    """Giving agents tools, and taking them: the `Attach` actions held,
    the templates they reach and the agents they reach,
    `{"actions":["attach"],"within":...,"agents":...}`. The rules:

    1. **One grant carries both reaches.** It allows an edit of an
       agent's `tools` only where it reaches both the template added or
       taken and the agent. Two grants, one reaching the template and
       another the agent, allow nothing together.
    2. **It is the whole of what such an edit takes.** No `edit` over the
       agent is asked beside it, and no other grant over the template.
    3. **Another daemon's tool has no template here.** It is reached
       where `within` is `"any"` or lists its template's id, never by a
       tag."""

    actions: list[Attach]
    """`attach`, `detach`, or both."""
    within: Within
    """The templates: `"any"`, `"attached"`, the tool templates listed,
    or the tags as a test."""
    agents: agents_within.Within
    """The agents: see `agents.Within`."""


class TagsVariant(Strict):
    """Tagging tool templates: putting tags on, taking them off, or
    both, reaching as far as an `OverVariant` grant may, and touching any
    tag or only the ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Within
    """How far: `"any"`, `"attached"`, the tool templates listed, or the
    tags as a test."""
    tags: shared_within.Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[list[Make] | OverVariant | AttachVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over tool templates allows, in one of four shapes told
apart on the wire by their very form, as `permission` states them: a
bare array of `Make` actions; an object of `Over` actions and how far
they reach; an object of `Attach` actions, the templates they reach and
the agents they reach; or an object of tagging actions, how far they
reach, and which tags. An object that is none of these - an action of
one shape among another's, a member missing, a `within` that is not
`"any"`, `"attached"`, `{"ids":[...]}` or a `Tags` - does not decode.
The shapes are tried in this order, as serde tries them."""

PERMISSION: TypeAdapter[list[Make] | OverVariant | AttachVariant | TagsVariant] = TypeAdapter(Permission)
