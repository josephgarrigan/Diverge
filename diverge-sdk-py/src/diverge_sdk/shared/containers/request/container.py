"""Asking for a container."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model, is_empty
from diverge_sdk.daemon.key.owner import Owner
from diverge_sdk.shared.error import JsonValue

from .fuse_mount import FuseMount
from .image import Image
from .volume_mount import VolumeMount
from .which import Index, OwnerVariant

__all__ = ["Container", "CONTAINER", "ContainerIndex", "ContainerOwner"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class ContainerIndex(Model):
    """A `Container` whose `Which` is an index: an agent's. See
    `Container`."""

    image: Image
    """The image: a digest and its references. Handed to the container
    at its registration, verbatim."""
    template: str
    """The template the container is made from, by id: the caller's word
    for what this container is an instance of."""
    index: U64
    """Its number among all the records the caller ever made from the
    template."""
    memory: U64
    """How much memory the container may have, in BYTES: a ceiling, not
    a hint."""
    disk: U64
    """How much the container may WRITE to its own filesystem, in BYTES.
    It does not govern the mounts."""
    volume_mounts: list[VolumeMount] = Field(default_factory=list[VolumeMount], exclude_if=is_empty)
    """Volumes the provider offers, made visible inside the container,
    applied in order. Absent when empty."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Files the caller serves LIVE, mounted one each over FUSE. Absent
    when empty."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Directories the caller serves LIVE, mounted one each over FUSE.
    Absent when empty."""
    arguments: JsonValue
    """What the image is told once, as the image defines it, for the
    container's life."""

    @property
    def which(self) -> Index:
        """The `Which` laid flat in it."""
        return Index(index=self.index)


class ContainerOwner(Model):
    """A `Container` whose `Which` is an owner: a tool's. See
    `Container`."""

    image: Image
    """The image: a digest and its references."""
    template: str
    """The template the container is made from, by id."""
    owner: Owner
    """Whose tool it is."""
    memory: U64
    """How much memory the container may have, in BYTES."""
    disk: U64
    """How much the container may WRITE to its own filesystem, in BYTES."""
    volume_mounts: list[VolumeMount] = Field(default_factory=list[VolumeMount], exclude_if=is_empty)
    """Volumes the provider offers. Absent when empty."""
    fuse_file_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Files the caller serves LIVE. Absent when empty."""
    fuse_directory_mounts: list[FuseMount] = Field(default_factory=list[FuseMount], exclude_if=is_empty)
    """Directories the caller serves LIVE. Absent when empty."""
    arguments: JsonValue
    """What the image is told once, as the image defines it."""

    @property
    def which(self) -> OwnerVariant:
        """The `Which` laid flat in it."""
        return OwnerVariant(owner=self.owner)


Container = ContainerIndex | ContainerOwner
"""Ask a provider to create a container. Everything here is what a
caller may CHOOSE, the same for every kind of container; what it may
not (the container's name, its ports, its entrypoint, its environment)
is not here at all. `Which` is flat beside `template`: `index` for an
agent's, `owner` for a tool's, so the
union is the members extended per variant, in the Rust's member order."""

CONTAINER: TypeAdapter[ContainerIndex | ContainerOwner] = TypeAdapter(Container)
