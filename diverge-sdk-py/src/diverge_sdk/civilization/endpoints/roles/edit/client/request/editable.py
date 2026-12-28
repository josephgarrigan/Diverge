"""The role as a patch sees it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict
from diverge_sdk.civilization.grant.grant import Grant

__all__ = ["Editable"]


class Editable(Strict):
    """The members of a role an edit may change, as one JSON document:
    what a patch is applied to, and what its result must be again (every
    member present, and no member this type does not have). The name is
    not among them: a role is reached by its name alone, so a new name is
    a new role."""

    description: str | None = None
    """What the role is for, in words. `null`, none."""
    grants: list[Grant] = Field(default_factory=list[Grant])
    """The grants, in order: see `Grant`. Empty, the role allows
    nothing."""
