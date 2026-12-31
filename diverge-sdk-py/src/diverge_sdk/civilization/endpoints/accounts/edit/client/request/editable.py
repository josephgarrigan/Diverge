"""The account as a patch sees it."""

from __future__ import annotations

from diverge_sdk._model import Strict
from diverge_sdk.civilization.authorizer.authorizer import Authorizer

__all__ = ["Editable"]


class Editable(Strict):
    """The members of an account an edit may change, as one JSON
    document: what a patch is applied to, and what its result must be
    again (every member present, a member the patch takes away read as
    absent or empty, and no member this type does not have). The
    identity is the account, and is not here: another identity is
    another account."""

    description: str | None = None
    """What the account is for, in words. `null`, none."""
    authorizer: Authorizer
    """What authorizes every request the account puts to the civilization:
    see `authorizer`. Required: a patch replaces it, and cannot take it
    away."""
