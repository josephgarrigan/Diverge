"""The account as a patch sees it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Strict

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
    roles: list[str] = Field(default_factory=list[str])
    """The roles it holds, by name, each one the civilization has and the
    caller holds the `grant` grant over. Empty, the account may do
    nothing."""
