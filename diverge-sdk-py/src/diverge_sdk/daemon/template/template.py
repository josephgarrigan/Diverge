"""What an agent is made from, less its name and what its
create adds."""

from __future__ import annotations

from typing import Annotated, Generic, TypeVar

from pydantic import BaseModel, Field

from diverge_sdk._model import is_empty, is_none
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.image import Image
from diverge_sdk.daemon.endpoints.agents.create.client.request.provider import Provider
from diverge_sdk.shared.error import JsonValue

from diverge_sdk.daemon._flat import Flat

__all__ = ["Template"]

TypeT = TypeVar("TypeT", bound=BaseModel)

_U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Template(Flat, Generic[TypeT]):
    """Everything an agent is made from that is the same for
    every one made from it, and that the image does not say for itself:
    what it is for, the image, what it is given beyond what the image
    needs, the arguments, the provider it runs on with the volumes it
    mounts there, and its FUSE mounts. What is not here is what differs
    one to the next (the name, and what the create adds) and what the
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

    # The provider and the mounts are the template's, and fixed

    A template may name the one provider every container made from it
    runs on, with the volumes of that provider each mounts, and FUSE
    mounts of providers' volumes. They are inside the hash; a template
    that names no provider leaves it to the create, and to its edit
    after; one that names a provider leaves no such choice. What a create
    adds is added beside the template's, never in place of it. A
    template that names a provider, or a mount, is one daemon's; one
    that names none travels, and hashes the same anywhere."""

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
    only, never the image's layers or the mounts."""
    arguments: JsonValue
    """What the image is told once, as the image defines it, for the
    container's life: handed to the container and not read here."""
    provider: Provider | None = Field(default=None, exclude_if=is_none)
    """The one provider every container made from the template runs on,
    and the volumes of that provider each mounts, named only with at
    least one volume mount. Absent, the template names none."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Files of providers' volumes served live across the daemon, mounted
    one each over FUSE into every container made from the template,
    before the create's own, in order. Absent from the JSON when
    empty."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Directories of providers' volumes served live across the daemon,
    mounted one each over FUSE into every container made from the
    template, before the create's own, in order. Absent from the JSON
    when empty."""

    def hashed(self) -> Template[TypeT]:
        """The template as its id hashes it: the same, with the image's
        references absent, since where the bytes may be fetched is not
        what the template is."""
        return self.model_copy(update={"image": self.image.model_copy(update={"references": []})})
