"""One grant's worth over images."""

from __future__ import annotations



from pydantic import TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.permission.within import Within
from diverge_sdk.shared.permission.images.action import Action
from diverge_sdk.civilization.grant.providers.reach import Reach

__all__ = ["Permission", "PERMISSION", "OverVariant"]


class OverVariant(Strict):
    """Over what exists: the `Action` actions held, reaching every one, or
    only those the `Reach` lets through, read as a test."""

    actions: list[Action]
    """The actions."""
    within: Within[Reach]
    """How far: `"any"`, or the reach as a test."""


Permission = OverVariant
"""What one grant over images allows, in the one shape `grant` states
for actions over what exists: an object of `Action` actions and how far they
reach. An object that is not this does not validate, and neither does a bare
array of actions, which is no shape of this grant."""

PERMISSION: TypeAdapter[OverVariant] = TypeAdapter(Permission)
