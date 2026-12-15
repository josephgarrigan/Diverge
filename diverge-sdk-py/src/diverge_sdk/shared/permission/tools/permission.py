"""One grant's worth over tools."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission import within as shared_within

from .over import Over
from .within import Within

__all__ = ["Permission", "PERMISSION", "OverVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over tools that exist: the `Over` actions held, reaching every
    one of them, the ones the agent has, the tool itself, the ones
    listed, or only those the `Tags` let through, read as a test."""

    actions: list[Over]
    """The actions."""
    within: Within
    """How far: `"any"`, `"attached"`, `"self"`, the tools listed, or the
    tags as a test. See `Within`."""


class TagsVariant(Strict):
    """Tagging tools: putting tags on, taking them off, or both,
    reaching as far as an `OverVariant` grant may, and touching any tag
    or only the ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Within
    """How far: `"any"`, `"attached"`, `"self"`, the tools listed, or the
    tags as a test. See `Within`: the reach of a tagging grant is the
    reach of any grant over tools, word for word."""
    tags: shared_within.Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[OverVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over tools allows, in one of two shapes told apart on
the wire by their very form, as `permission` states them: an object of
`Over` actions and how far they reach; or an object of tagging actions,
how far they reach, and which tags. There is no making shape: nothing on
the wire makes a tool. An object that is neither - an action of one
shape among the other's, a member missing, a `within` that is not
`"any"`, `"attached"`, `"self"`, `{"tools":[...]}` or a `Tags` - does
not decode. The shapes are tried in this order, as serde tries them."""

PERMISSION: TypeAdapter[OverVariant | TagsVariant] = TypeAdapter(Permission)
