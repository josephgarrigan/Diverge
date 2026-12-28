"""One grant's worth over the civilization's identities."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.reach import Reach
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission import within as shared_within

from .listed import Listed
from .make import Make
from .over import Over

__all__ = ["Permission", "PERMISSION", "OverVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over what exists: the `Over` actions held, reaching as far as
    `within` says, the tags read as a test."""

    actions: list[Over]
    """The actions."""
    within: Reach[Listed]
    """How far: `"any"`, the records listed, or the tags as a test. See `Reach`."""


class TagsVariant(Strict):
    """Tagging: putting tags on, taking them off, or both, reaching as
    far as an `OverVariant` grant may, and touching any tag or only the
    ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Reach[Listed]
    """How far: the reach of a tagging grant is the reach of any grant
    over the kind, word for word."""
    tags: shared_within.Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[list[Make] | OverVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over the civilization's identities allows, in one of three shapes
told apart on the wire by their very form: a bare array of `Make`
actions; an object of `Over` actions and how far they reach, by tags; or
an object of tagging actions, how far they reach, and which tags. An
object that is none of these - an action of one shape among another's, a
member missing - does not decode. The shapes are tried in this order, as
serde tries them."""

PERMISSION: TypeAdapter[list[Make] | OverVariant | TagsVariant] = TypeAdapter(Permission)
