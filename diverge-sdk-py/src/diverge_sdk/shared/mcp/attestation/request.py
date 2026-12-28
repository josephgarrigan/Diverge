"""A request's `_meta`, as a tool container reads it."""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any, TypeVar

from pydantic import TypeAdapter, ValidationError

from ..meta import KEY
from .caller import CALLER, AgentVariant, Client, Public, ToolVariant
from .error import Error

__all__ = ["request"]

T = TypeVar("T")


def read(meta: Mapping[str, Any], adapter: TypeAdapter[T]) -> T:
    """The value under `KEY`, as the adapter's type."""
    if KEY not in meta:
        raise Error("missing")
    try:
        return adapter.validate_python(meta[KEY])
    except ValidationError as cause:
        raise Error("invalid") from cause


def request(meta: Mapping[str, Any]) -> AgentVariant | Client | ToolVariant | Public:
    """The `_meta` of a request a tool container received, read as the
    `Caller` the civilization attested: the agent calling from inside the
    harness, with its image, or the caller from outside, by the identity
    the civilization authorized it as.

    For tools in tool containers alone: it is the params' `_meta` of
    every request and every notification of a caller's session that
    carries this (`server/discover`, `initialize`,
    `subscriptions/listen`, `list_tools`, `list_resources`, `call_tool`,
    `read_resource`, the notifications), and nothing an agent container
    receives does. A `_meta` without `KEY` is `Error` `missing`; one
    whose value is not a caller (a tool's kind, or not the type) is
    `invalid`."""
    return read(meta, CALLER)
