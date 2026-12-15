"""A tool template as a get or a list answers it: with its arguments,
or without them."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.provider import Provider
from diverge_sdk.daemon.expose.expose import Expose
from diverge_sdk.shared.containers.dependencies.mount import Mount
from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.error import JsonValue

__all__ = ["Shown"]


class Shown(Model):
    """A tool `Template` as an answer carries it: every member of it,
    the `arguments` only where the request asked for them.

    A template's arguments are what its image is told, and an image may be
    told a credential: so whether an answer carries them is the request's
    to say (its `arguments` member, required) and the caller's to be
    allowed, by the `arguments` action over the tool or the template the
    answer is of. Asked for and allowed, `arguments` is the template's
    own, verbatim; not asked for, the member is absent, and what is left
    is not the bytes the id is the hash of. Every other member is the
    template's, as it was made. This is an answer's shape alone: what a
    create is given and a program declares is a `Template`, whose
    arguments are required."""

    image: Image
    """The image: a digest and its references. See `Image`."""
    extra_memory: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The template's `extra_memory`, in bytes."""
    extra_disk: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The template's `extra_disk`, in bytes."""
    arguments: JsonValue | None = Field(default=None, exclude_if=is_none)
    """The template's `arguments`, where the request said
    `"arguments": true`. Absent where it said `false`: absent is not
    shown, and never a template without arguments, which has none."""
    provider: Provider | None = Field(default=None, exclude_if=is_none)
    """The template's `provider`, with its volume mounts. Absent, the
    template names none."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """The template's `fuse_file_mounts`. Absent when empty."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """The template's `fuse_directory_mounts`. Absent when empty."""
    agent_fuse_file_mounts: list[Mount] = Field(default_factory=list[Mount], exclude_if=is_empty)
    """The template's `agent_fuse_file_mounts`. Absent when empty."""
    agent_fuse_directory_mounts: list[Mount] = Field(default_factory=list[Mount], exclude_if=is_empty)
    """The template's `agent_fuse_directory_mounts`. Absent when empty."""
    expose: list[Expose] = Field(default_factory=list[Expose], exclude_if=is_empty)
    """The template's `expose`. Absent when empty."""

    @classmethod
    def of(cls, template: Template, arguments: bool) -> Shown:
        """`template` as an answer carries it: whole where `arguments`, and
        with the arguments left out where not."""
        return cls(
            image=template.image,
            extra_memory=template.extra_memory,
            extra_disk=template.extra_disk,
            arguments=template.arguments if arguments else None,
            provider=template.provider,
            fuse_file_mounts=list(template.fuse_file_mounts),
            fuse_directory_mounts=list(template.fuse_directory_mounts),
            agent_fuse_file_mounts=list(template.agent_fuse_file_mounts),
            agent_fuse_directory_mounts=list(template.agent_fuse_directory_mounts),
            expose=list(template.expose),
        )
