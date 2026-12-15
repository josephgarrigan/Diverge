"""A template as a get or a list answers it: with its arguments, or
without them."""

from __future__ import annotations

from typing import Annotated, Generic, TypeVar, cast

from pydantic import BaseModel, Field

from diverge_sdk._model import is_empty, is_none
from diverge_sdk.daemon.endpoints.agents.create.client.request.fuse_mount import FuseMount
from diverge_sdk.daemon.endpoints.agents.create.client.request.image import Image
from diverge_sdk.daemon.endpoints.agents.create.client.request.provider import Provider
from diverge_sdk.shared.error import JsonValue

from diverge_sdk.daemon._flat import Flat
from .template import Template

__all__ = ["Shown", "shown"]

TypeT = TypeVar("TypeT", bound=BaseModel)

_U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class Shown(Flat, Generic[TypeT]):
    """A `Template` as an answer carries it: every member of it, the
    `arguments` only where the request asked for them.

    A template's arguments are what its image is told, and an image may
    be told a credential: so whether an answer carries them is the
    request's to say (its `arguments` member, required) and the caller's
    to be allowed, by the `arguments` action over the template. Asked
    for and allowed, `arguments` is the template's own, verbatim; not
    asked for, the member is absent, and what is left is not the bytes
    the id is the hash of. This is an answer's shape alone: a template
    handed to a create is a `Template`, whose arguments are required."""

    type: TypeT
    """What the family says of itself, flat among the members: its
    `type`, `agent`."""
    image: Image
    """The image: a digest and its references."""
    extra_memory: _U64
    """The template's `extra_memory`, in bytes."""
    extra_disk: _U64
    """The template's `extra_disk`, in bytes."""
    arguments: JsonValue | None = Field(default=None, exclude_if=is_none)
    """The template's `arguments`, where the request said
    `"arguments": true`. Absent where it said `false`."""
    provider: Provider | None = Field(default=None, exclude_if=is_none)
    """The template's `provider`, with its volume mounts. Absent, the
    template names none."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """The template's `fuse_file_mounts`."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """The template's `fuse_directory_mounts`."""


def shown(template: Template[TypeT], arguments: bool) -> Shown[TypeT]:
    """The template as an answer carries it: whole where `arguments`,
    and with the arguments left out where not. The Rust's
    `Template::shown`."""
    kind = type(template).model_fields["type"].annotation
    made = cast("type[Shown[TypeT]]", Shown[kind])  # pyright: ignore[reportInvalidTypeArguments]
    return made(
        type=template.type,
        image=template.image,
        extra_memory=template.extra_memory,
        extra_disk=template.extra_disk,
        arguments=template.arguments if arguments else None,
        provider=template.provider,
        fuse_file_mounts=template.fuse_file_mounts,
        fuse_directory_mounts=template.fuse_directory_mounts,
    )
