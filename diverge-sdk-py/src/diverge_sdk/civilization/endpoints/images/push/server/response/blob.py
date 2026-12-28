"""A blob pulled from the client."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model

__all__ = ["Blob"]


class Blob(Model):
    """One blob the provider pulled from the client, through the civilization, and
    verified: the push's progress. The provider's `Blob`, as it gave it.

    Sent once per blob the provider asked for, after its bytes arrived
    whole and hashed to its digest, and never for a blob the provider held
    already or took from a registry. A push that pulls nothing sends none."""

    digest: str
    """The blob's digest, `<algorithm>:<hex>`."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its size in BYTES."""
