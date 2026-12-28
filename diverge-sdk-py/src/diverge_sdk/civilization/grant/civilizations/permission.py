"""One grant's worth over the remote civilizations the civilization reaches."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.tagging import Tagging
from diverge_sdk.shared.permission.within import Within
from diverge_sdk.shared.permission.civilizations.make import Make
from diverge_sdk.shared.permission.civilizations.over import Over
from diverge_sdk.civilization.endpoints.civilizations.list.client.request.filter import Filter

__all__ = ["Permission", "PERMISSION", "OverVariant", "TagsVariant"]


class OverVariant(Strict):
    """Over what exists: the `Over` actions held, reaching every one, or
    only those the `Filter` lets through, read as a test."""

    actions: list[Over]
    """The actions."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""


class TagsVariant(Strict):
    """Tagging: putting tags on, taking them off, or both, reaching every one
    or only those the `Filter` lets through, and touching any tag or only
    the ones listed."""

    actions: list[Tagging]
    """`tag`, `untag`, or both."""
    within: Within[Filter]
    """How far: `"any"`, or the filter as a test."""
    tags: Within[list[str]]
    """Which tags: `"any"`, or only these."""


Permission = Annotated[list[Make] | OverVariant | TagsVariant, Field(union_mode="left_to_right")]
"""What one grant over the remote civilizations the civilization reaches allows, in one of three shapes told apart on the wire by
their very form, as `grant` states them: a bare array of `Make` actions; an object of `Over` actions and how far they reach; or an object of
tagging actions, how far they reach, and which tags. An object that is
none of these (an action of one shape among another's, a member missing)
does not validate. The shapes are tried in this order, as serde tries
them."""

PERMISSION: TypeAdapter[list[Make] | OverVariant | TagsVariant] = TypeAdapter(Permission)
