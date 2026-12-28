"""What a provider does, of everything the specification lets a provider
do."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none

from .containers_capabilities import ContainersCapabilities
from .images_capabilities import ImagesCapabilities

__all__ = ["Capabilities"]


class Capabilities(Model):
    """Which of the specification's optional parts this provider serves.

    Every provider serves every endpoint's wire (it reads every request and
    answers it) but not every provider does everything a request may ask: one
    runs no containers, one has no Store, one pulls from no registry, one
    exposes nothing. Each such part is one member here, and a request past it is
    not a failure but a refusal the endpoint has a variant of its own for. Flat,
    and tolerant: a member absent is the capability absent; a member a reader
    does not know is ignored. `images` and `expose` are always
    written; `containers` only where held out."""

    containers: ContainersCapabilities | None = Field(default=None, exclude_if=is_none)
    """The provider runs containers, and for which platforms. Absent, it
    runs none, and each run answers `unsupported`."""
    images: ImagesCapabilities = Field(default_factory=ImagesCapabilities)
    """What the provider does with images: see `ImagesCapabilities`."""
    expose: bool = False
    """The provider serves, to the public, what the identities connected
    to it expose. `False`, `expose.url` and `expose.run` each answer
    `unsupported`."""


