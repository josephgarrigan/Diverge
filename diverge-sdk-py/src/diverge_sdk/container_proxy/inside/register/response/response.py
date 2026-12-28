"""What `POST /register` answers with: the dependencies the program wants
beside it, each one a tool container the caller deploys, and the
permissions it holds over the civilization."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.permission.grant import Grant

__all__ = ["Response"]


class Response(Model):
    """The body of a `2xx` to `POST /register`.

    Fixed for the container's life, as the arguments are: registration
    happens once, and this is what the program says it needs, once. An
    empty answer (`{}` is one) is a program that needs nothing and asks
    the civilization for nothing. The proxy carries the members to the provider
    on its `Begun`, and the provider asks the caller to deploy each
    dependency and to hold the program to its permissions; see
    `shared.containers.dependencies.Template` for what a dependency is,
    and for what the image can say of one and what it cannot, and
    `shared.permission.Grant` for a permission."""

    dependencies: list[Template] = Field(default_factory=list[Template], exclude_if=is_empty)
    """The dependencies, in the order the program names them. A tool
    container's are ignored."""
    permissions: list[Grant] = Field(default_factory=list[Grant], exclude_if=is_empty)
    """What the program may ask of the civilization, as grants: the whole of its
    authority for this run, held to nothing else, and declared again at
    every start. Either kind of container's. Absent, none: everything the
    program asks that a grant judges is refused. No grant judges the
    civilization's `info`: it is served whatever is declared."""
