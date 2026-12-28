"""What an agent is made from, less its name."""

from __future__ import annotations

from typing import Annotated, Generic, TypeVar

from pydantic import BaseModel, Field

from diverge_sdk.civilization.endpoints.agents.create.client.request.image import Image
from diverge_sdk.shared.error import JsonValue

from diverge_sdk.civilization._flat import Flat

__all__ = ["Template"]

TypeT = TypeVar("TypeT", bound=BaseModel)

_U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Template(Flat, Generic[TypeT]):
    """Everything an agent is made from that is the same for
    every one made from it, and that the image does not say for itself:
    what it is for, the image, what it is given beyond what the image
    needs, and the arguments. What is not here is what differs
    one to the next (the name) and what the
    image says of itself in its document: the memory and the disk it
    needs.

    # One shape, typed

    `TypeT` is what the family says of itself, flat among the members:
    `agents.templates.AgentType`, which is `"type":"agent"` and nothing
    beside it, so an agent template is `{"type":"agent",...}`. A tool
    template is not this shape: it is a
    `shared.containers.dependencies.Template`, which carries no `type`,
    so the two hash apart however alike the rest.

    # The image's kind is the template's

    An agent template's image is one whose document's `type` is `agent`:
    an agent's create from a template of an image of the other kind is
    that create's error.

    # Fixed, and anywhere's

    Nothing of a template changes after its create. It names no provider
    (the civilization chooses one at each start of what is made from it),
    so it hashes the same anywhere."""

    type: TypeT
    """What the family says of itself, flat among the members: its
    `type`, `agent`. Inside the hash."""
    image: Image
    """The image: a digest and its references. The id hashes it with the
    references absent: see `hashed`."""
    extra_memory: _U64
    """How much memory the container has beyond what its image says it
    needs, in BYTES. `0` gives it what the image needs and no more. The
    limit is the image's own `memory` and this, summed: a sum past
    2**64 - 1 is the create's error. A ceiling, not a hint: a process
    that exceeds it is killed by the kernel rather than told."""
    extra_disk: _U64
    """How much the container may WRITE beyond what its image says it
    needs, in BYTES, summed with the image's own `disk` as
    `extra_memory` is. The limit is on the container's own filesystem
    only, never the image's layers."""
    arguments: JsonValue
    """What the image is told once, as the image defines it, for the
    container's life: handed to the container and not read here."""

    def hashed(self) -> Template[TypeT]:
        """The template as its id hashes it: the same, with the image's
        references absent, since where the bytes may be fetched is not
        what the template is."""
        return self.model_copy(update={"image": self.image.model_copy(update={"references": []})})
