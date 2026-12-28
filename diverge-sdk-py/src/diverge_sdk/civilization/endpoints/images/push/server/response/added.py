"""Platforms of the image, added."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers.response.source import Source

__all__ = ["Added"]


class Added(Model):
    """Some of the platforms a push named, now in the civilization's Store on the
    provider: one of the pushes a push is made of, ended well.

    The rules:

    1. **One per source.** A push whose source is the civilization is one push
       to the provider for each source the civilization found, each naming the
       platforms that source supplies, all at once. Each that ends with
       the platforms in the Store is one of these, sent as it ends. A push
       whose source is the client is one push, and sends one.
    2. **All of these, or none of them.** The platforms of one are added
       together: a push to the provider that fails adds none of its own,
       and takes back none of another's.
    3. **What was added stays.** A push that ends in a failure after one
       of these still holds what it reported."""

    platforms: list[str]
    """The platforms now held, each a platform string."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)] | None = Field(default=None, exclude_if=is_none)
    """The image's size in BYTES as the provider counts it once these are
    held; absent where the provider held them all already."""
    source: Source
    """Where the provider took them from: its own Store, where it held them
    already; a registry it uses; or its caller, the civilization, which proved
    the source holds them."""
