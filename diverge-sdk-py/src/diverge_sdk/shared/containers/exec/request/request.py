"""One command to run."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Request", "encode", "decode"]


class Request(Model):
    """Run one command in the container, as `exec` states: an argv run as
    it is, no shell between, its stdin the null device."""

    argv: list[str]
    """The command and its arguments, run as they are, no shell between:
    the first item a path, or a name looked up on the container's
    `PATH`. At least one item."""
    cwd: list[str] | None = Field(default=None, exclude_if=is_none)
    """Where it runs, as path components from the container's root;
    absent, the container's own working directory (the image's
    `WORKDIR`)."""
    env: dict[str, str] = Field(default_factory=dict[str, str], exclude_if=is_empty)
    """Variables set for it, over the container's own environment, in
    their order; absent, none."""


def encode(request: Request) -> bytes:
    """Its JSON, and nothing in front of it."""
    return json(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON."""
    return value_of(Request, data)
