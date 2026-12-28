"""A blob the registry took."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model

__all__ = ["Uploaded"]


class Uploaded(Model):
    """One blob the provider sent to the registry: the publish's progress.
    The provider's `Blob`, as it gave it.

    Sent once per blob the registry took, after it accepted the blob
    whole, and never for a blob the registry held already."""

    digest: str
    """The blob's digest, `<algorithm>:<hex>`."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its size in BYTES."""
