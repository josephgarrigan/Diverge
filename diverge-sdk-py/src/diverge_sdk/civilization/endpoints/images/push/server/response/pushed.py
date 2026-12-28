"""The image, pushed."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.shared.containers.response.source import Source

__all__ = ["Pushed"]


class Pushed(Model):
    """The image pushed into the civilization's Store on the provider: the
    provider's `Pushed`, as it gave it."""

    digest: str
    """The manifest digest of the image as the provider holds it,
    `<algorithm>:<hex>`: the request's, and what a template's image names."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its size in BYTES, as the provider counts it against the Store's
    capacity."""
    source: Source
    """Where the provider took it from: a registry it uses, or the client,
    who proved it holds it. Never `Store`: a digest owned already is
    `Exists`. Of a push made of several, the last to end's."""
    platforms: list[str]
    """Every platform the push named, all now held."""
