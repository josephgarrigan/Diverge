"""One operation of a patch, and the patch as a list of them."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.shared.error import JsonValue

__all__ = ["Operation", "OPERATION", "Patch", "PATCH", "Add", "Remove", "Replace", "Move", "Copy", "Test", "name"]


class Add(Model):
    """Put `value` at `path`: made or replaced in an object, inserted or
    appended in a list."""

    op: Literal["add"] = "add"
    path: str
    """Where."""
    value: JsonValue
    """What."""


class Remove(Model):
    """Take away what is at `path`, which must exist."""

    op: Literal["remove"] = "remove"
    path: str
    """Where."""


class Replace(Model):
    """Put `value` where something already is at `path`."""

    op: Literal["replace"] = "replace"
    path: str
    """Where."""
    value: JsonValue
    """What."""


class Move(Model):
    """Take away what is at `from` and add it at `path`."""

    op: Literal["move"] = "move"
    from_: str = Field(alias="from")
    """Where from."""
    path: str
    """Where to, not inside `from`."""


class Copy(Model):
    """Add at `path` a copy of what is at `from`."""

    op: Literal["copy"] = "copy"
    from_: str = Field(alias="from")
    """Where from."""
    path: str
    """Where to."""


class Test(Model):
    """Fail the patch unless what is at `path` equals `value`."""

    op: Literal["test"] = "test"
    path: str
    """Where."""
    value: JsonValue
    """What it must be."""


Operation = Annotated[Add | Remove | Replace | Move | Copy | Test, Field(discriminator="op")]
"""One operation of RFC 6902, on one place in the document. JSON tagged
by `op`: `{"op":"add","path":"/x/-","value":...}`.

# The path

`path`, and `from`, are JSON Pointers, RFC 6901: the empty string is the
whole document; `/a/b` the member `b` of the member `a`; `/list/0` the
first element of `list`, `/list/-` the place after its last, which only
an `add` may name; `~1` in a token is `/` and `~0` is `~`. A pointer
that is not one fails the patch.

# What each does

`add` puts the value at the path: into an object, as the member, made or
replaced; into a list, inserted at the index, the rest moving up, or at
`-` appended; at the empty path, the whole document replaced. `remove`
takes away what is at the path, which must exist. `replace` puts the
value where one already is. `move` takes what is at `from` and adds it
at `path`, which may not be inside `from`. `copy` adds at `path` what is
at `from`. `test` fails the patch unless what is at the path equals the
value, as JSON values are equal."""

OPERATION: TypeAdapter[Add | Remove | Replace | Move | Copy | Test] = TypeAdapter(Operation)

Patch = list[Operation]
"""A JSON Patch: operations applied in order to one document, whole or
not at all."""

PATCH: TypeAdapter[list[Add | Remove | Replace | Move | Copy | Test]] = TypeAdapter(Patch)


def name(operation: Add | Remove | Replace | Move | Copy | Test) -> str:
    """The operation's name, as `op` spells it. The Rust's
    `Operation::name`."""
    return operation.op
