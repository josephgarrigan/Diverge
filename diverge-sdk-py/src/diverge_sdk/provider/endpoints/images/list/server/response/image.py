"""One image in the caller's Store."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.shared.containers.request.reference import Reference
from diverge_sdk.wire import postcard

from .... import _codec

__all__ = ["Image", "key", "write_image", "read_image"]


class Image(Model):
    """An image the caller owns in its Store on the provider: one it
    built, pushed or merged there, by its digest.

    `digest` is what it is, and the only way it is named; `bytes` how big it is;
    `created` when the caller came to own it; `manifest_platforms` the platforms
    its manifest names; `platforms` those of them the caller holds; and
    `references` where the caller has published it. That is the whole of what a
    listing says about one. What the image says of itself is in its own
    `/.diverge/DIVERGE.md`, which a `read` answers. The bytes under a digest
    never change, so a listing tells an image added and removed, and changed
    when a push adds platforms to what is held of it, when a delete that names
    platforms takes some of them from it, and when a publish adds a reference,
    and for nothing else.

    On the wire, postcard, its members in this order."""

    digest: str
    """The manifest digest of the image as the provider holds it,
    `<algorithm>:<hex>`: what a container request names, and the key of
    the listing."""
    bytes: int = Field(ge=0)
    """Its size in BYTES: every blob it reaches and its manifests, as
    the provider counts them against the Store's capacity."""
    created: int = Field(ge=0)
    """When the caller came to own it (the push or the merge ended) in SECONDS since the Unix epoch."""
    manifest_platforms: list[str]
    """The platforms the image's manifest names, in the manifest's
    order: what the digest is for, and never changes."""
    platforms: list[str]
    """The platforms the caller holds of it, in the same order: equal to
    `manifest_platforms`, the image is whole; fewer, a push adds the rest
    and a publish is refused until it does."""
    references: list[Reference]
    """Where the caller has published it: each a registry and a
    repository path there, each once, in the order published."""


def key(image: Image) -> str:
    """Keyed by the digest: one image is one digest in one caller's
    Store."""
    return image.digest


def write_image(writer: postcard.Writer, image: Image) -> None:
    """The image as postcard: its members in declaration order."""
    writer.string(image.digest).varint(image.bytes).varint(image.created)
    _codec.write_strings(writer, image.manifest_platforms)
    _codec.write_strings(writer, image.platforms)
    writer.seq(image.references, _codec.write_reference)


def read_image(reader: postcard.Reader) -> Image:
    """The image, read from postcard."""
    digest = reader.string()
    size = reader.varint()
    created = reader.varint()
    manifest_platforms = _codec.read_strings(reader)
    platforms = _codec.read_strings(reader)
    references = reader.seq(_codec.read_reference)
    return Image(
        digest=digest,
        bytes=size,
        created=created,
        manifest_platforms=manifest_platforms,
        platforms=platforms,
        references=references,
    )
