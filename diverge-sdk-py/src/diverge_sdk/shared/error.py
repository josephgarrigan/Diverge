"""The one failure."""

from __future__ import annotations

from pydantic import JsonValue, TypeAdapter

from diverge_sdk import MAX_VALUE_SIZE

__all__ = ["Error", "ERROR", "JsonValue", "too_large", "encode", "decode"]

Error = JsonValue
"""A failure, as every endpoint answers one: a JSON value and nothing
more. It says so little on purpose: a failure that means different
things in different modules is a failure every consumer has to learn
twice, so the value is the server's to shape and the client's to show.
It is JSON even inside a postcard payload, since an arbitrary value has
no form in a format with no self-description."""

ERROR: TypeAdapter[JsonValue] = TypeAdapter(JsonValue)


def too_large(kind: str, what: str) -> Error:
    """The failure of what is over `MAX_VALUE_SIZE`: `kind` whose it is,
    `what` what was. The same words whoever finds it."""
    return {"kind": kind, "error": f"{what} is over {MAX_VALUE_SIZE} bytes"}


def encode(error: Error) -> bytes:
    """The error as compact JSON."""
    from diverge_sdk.wire.encode import json

    return json(error, ERROR)


def decode(data: bytes) -> Error:
    """The error out of its JSON."""
    from diverge_sdk.wire.decode import parse

    return parse(ERROR, data)
