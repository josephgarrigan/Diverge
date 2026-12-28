"""What the container's program declared when it registered."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.permission.grant import Grant

__all__ = ["Registered"]


class Registered(Model):
    """The program's answer to its registration, as `Begun` carries it:
    the dependencies it declared, each a tool container the caller
    deploys, and the permissions it holds over the civilization. Both are the
    container's for its life. The provider carries them to the caller in
    one `registration` ask when either is non-empty, and reads neither."""

    dependencies: list[Template] = Field(default_factory=list[Template], exclude_if=is_empty)
    """The dependencies, in the order the program declared them: see
    `shared.containers.dependencies`. Absent when empty."""
    permissions: list[Grant] = Field(default_factory=list[Grant], exclude_if=is_empty)
    """What the program may ask of the civilization, as grants, in the order it
    declared them: see `shared.permission.Grant`. Absent when empty."""
