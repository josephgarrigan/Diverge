"""The request that runs a command."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization import reference
from diverge_sdk.shared.containers.exec import request as exec_request
from diverge_sdk.shared.relay import Relay
from diverge_sdk.wire.decode import DecodeError, parse, split_tag
from diverge_sdk.wire.encode import json, tagged

__all__ = ["Frame", "TAG", "encode", "decode"]


class Frame(Model):
    """Run one command in an agent's container. One JSON object: the
    agent, then the command's own members (`argv`, `cwd`, `env`) as
    `shared.containers.exec.request.Request` states them, flattened in."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
    agent: reference.Agent
    """Whose container: see `reference.Agent`."""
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

    @property
    def command(self) -> exec_request.Request:
        """The command: `argv`, `cwd` and `env`, as the
        `shared.containers.exec.request.Request` they are flattened
        from."""
        return exec_request.Request(argv=self.argv, cwd=self.cwd, env=self.env)


TAG = 115
"""This frame's tag among the scope-opening requests: one byte at the
front of the payload, which is what tells a reader which request it
holds. See the table in `civilization.endpoints` for the whole allocation."""


def encode(frame: Frame) -> bytes:
    """The tag, then the frame as JSON."""
    return tagged(TAG, json(frame))


def decode(data: bytes) -> Frame:
    """The frame out of its payload: the tag checked, then the JSON."""
    tag, rest = split_tag(data)
    if tag != TAG:
        raise DecodeError("unexpected_tag", tag)
    return parse(Frame, rest)
