"""The one image, of the parts."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none

__all__ = ["Merged"]


class Merged(Model):
    """The one image the parts of a publish make, in the civilization's Store on
    the provider: the provider's merge, as it answered it."""

    digest: str
    """Its manifest digest, `<algorithm>:<hex>`: what is published, and the
    same for the same parts on every provider."""
    created: bool
    """Whether this request made it: `false` where the civilization owned an image
    of the digest there already, and nothing was added."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """Its size in BYTES as the provider counts it; absent where it was there
    already."""
