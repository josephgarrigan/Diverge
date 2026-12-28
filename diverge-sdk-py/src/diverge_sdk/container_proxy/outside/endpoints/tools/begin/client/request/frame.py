"""What a client's request frame carries for a tool container begin."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.container_proxy.outside.endpoints import _tagged_json
from diverge_sdk.civilization.key.owner import Owner
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.containers.request.which import Index, OwnerVariant
from diverge_sdk.shared.error import JsonValue

__all__ = ["Frame", "FRAME", "FrameIndex", "FrameOwner", "of", "encode", "decode"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class FrameIndex(Model):
    """A begin of an agent's container, the record named by its `index`.
    See `Frame`."""

    arguments: JsonValue
    """The arguments, as the image defines them."""
    template: str
    """The template the container is made from, by id, as the `template`
    of the request that made the container names it."""
    index: U64
    """Which record of that template the container is: `Which`'s
    `index`, flat beside `template`."""
    image: Image
    """The image the container runs, as the `image` of the request that
    made the container names it: the digest, and its references, absent
    when there are none. The server's to supply, from that request."""

    @property
    def which(self) -> Index:
        """Which record of the template, as `shared.containers.request.Which`."""
        return Index(index=self.index)


class FrameOwner(Model):
    """A begin of a tool's container, the record named by its `owner`: a
    tool's is always its `owner`. See `Frame`."""

    arguments: JsonValue
    template: str
    owner: Owner
    """Which record of that template the container is: `Which`'s
    `owner`, flat beside `template`."""
    image: Image

    @property
    def which(self) -> OwnerVariant:
        """Which record of the template, as `shared.containers.request.Which`."""
        return OwnerVariant(owner=self.owner)


Frame = FrameIndex | FrameOwner
"""Begin the server's work on a tool container, and hand it its arguments.

The arguments are the `arguments` of the request that made the
container, typed to the same depth for the same reason: a JSON value,
because the image defines what it takes, and what the value may be is
what the image's `info` answers. They ride the begin rather than a
channel of their own because they are handed over exactly once, first,
and never change: the container that has begun is a container that
holds its arguments, and `Begun` says both.

The template rides beside them: the id of the template the container is
made from, as the run request named it, handed to the program with them
and read by nothing else. Which record of that template the container
is rides with it, by the same way and for the same reader: `Which`, flat
beside `template`, so the frame is the members extended per variant, in
the Rust's member order (`arguments`, `template`, `index` or `owner`,
`image`).

The image rides beside them too: the `image` of the request that made
the container, verbatim, its references with it. It is the server's to
supply: the provider holds it, having deployed the container from it,
and puts it here from the run request it is serving. The proxy hands it
to the program with the arguments and the template, and reads it for
nothing else: it sets nothing under `_meta` on what it relays.

# Once, and first

The server opens this before any other scope on the connection, and
never again on it: a second begin is answered with an error and
finished, and the first goes on."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_TAG = 1
"""This frame's tag among the scope-opening requests: see the table in
`outside.endpoints`."""


def of(arguments: JsonValue, template: str, which: Index | OwnerVariant, image: Image) -> Frame:
    """The frame of these members: the Rust's struct literal, `which`
    laid flat."""
    if isinstance(which, Index):
        return FrameIndex(arguments=arguments, template=template, index=which.index, image=image)
    return FrameOwner(arguments=arguments, template=template, owner=which.owner, image=image)


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return _tagged_json.encode(_TAG, frame)


def decode(data: bytes) -> Frame:
    """The frame out of its payload, its tag checked."""
    return _tagged_json.decode(_TAG, FRAME, data)
