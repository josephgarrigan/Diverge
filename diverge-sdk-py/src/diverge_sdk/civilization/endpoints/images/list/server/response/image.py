"""One image in a Store of the civilization's, as its provider lists it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.shared.containers.request.reference import Reference

__all__ = ["Image", "key"]


class Image(Model):
    """One image the civilization owns: the provider whose Store it is in, and what
    that provider's listing says of it — its digest, its size, and when
    the civilization came to own it. No creator and no tags: an image is no
    record of the civilization's, and the Store on a provider is the civilization's
    own, whichever account built or pushed into it.

    The digest is what a template's image names: a container the civilization
    runs on that provider naming it runs it from the Store, with nothing
    pulled and nobody asked."""

    provider: Identity
    """The provider whose Store of the civilization's holds it: see `Identity`."""
    digest: str
    """The manifest digest of the image as the provider holds it,
    `<algorithm>:<hex>`: the whole of how it is named, with the provider."""
    bytes: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """Its size in BYTES: every blob it reaches and its manifests, as the
    provider counts them against the Store's capacity."""
    created: UtcDateTime
    """When the civilization came to own it — the push or the merge ended — as the
    provider says: its listing's seconds since the Unix epoch, as an RFC
    3339 timestamp in UTC."""
    manifest_platforms: list[str]
    """The platforms the image's manifest names, each a platform string, in
    the manifest's order: what the digest is for."""
    platforms: list[str]
    """The platforms the civilization holds of it on the provider: those of
    `manifest_platforms` a push or a merge brought in. Equal to it, the
    image is whole; fewer, a push adds the rest."""
    references: list[Reference] = Field(default_factory=list[Reference], exclude_if=is_empty)
    """Where it was published from that provider: each a registry and a
    repository path there. Absent when empty."""


def key(image: Image) -> tuple[Identity, str]:
    """Keyed by the provider and the digest: see `shared.listing.Keyed`."""
    return (image.provider, image.digest)
