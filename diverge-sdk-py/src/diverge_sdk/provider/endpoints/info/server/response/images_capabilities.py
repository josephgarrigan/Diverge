"""What a provider does with images."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty

__all__ = ["ImagesCapabilities"]


class ImagesCapabilities(Model):
    """What the provider does with images: whether it keeps the Store, and the registries it pulls from. A provider
    that does nothing with images sends an empty object."""

    store: bool = False
    """The provider keeps the Store for its callers. `True`, it answers
    `images.list`, `push`, `merge`, `publish` and `delete`, and
    `images.read` looks in it first. `False`, each of the five answers
    `unsupported`, and `read` answers `unsupported` when `registries` is
    empty as well."""
    registries: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """The registries the provider pulls from, each a host. Absent,
    none."""

