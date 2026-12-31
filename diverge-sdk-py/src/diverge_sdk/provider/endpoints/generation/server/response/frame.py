"""What a server's response frame carries for a generation request."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model, Strict
from diverge_sdk.wire.decode import DecodeError, split_tag, value_of
from diverge_sdk.wire.encode import json, tagged

from ...generation import Generation

__all__ = ["Stale", "StaleVariant", "Frame", "FRAME", "encode", "decode"]


class Stale(Model):
    """What a stale statement is answered with: the generation it was
    compared with, which the one stated is less than:
    `{"generation":"1766200000000000"}`."""

    generation: Generation
    """The greatest generation any other connection of the identity is
    in."""


class StaleVariant(Strict):
    """The generation stated is less than that of another connection of
    the identity. Tag `1`. Sent first and alone; the finish follows it,
    and the provider ends the connection."""

    stale: Stale


Frame = Literal["current"] | StaleVariant
"""A generation request's answer: taken, or stale.

A payload leads with one byte saying which (`0` for `current`, `1` for
`stale`) and the rest is nothing for `current`, or the `Stale` as JSON.
`current` is the generation stated taken: it carries nothing, is sent
first and alone, and the finish follows it.

| the scope | means |
|-----------|-------|
| current, then a finish | the connection is in the generation it stated; every other connection of the identity in a lesser one is told to end |
| stale, then a finish | another connection of the identity is in a greater generation; the provider ends the connection |
| a finish alone | the connection is ending already, and nothing was judged |"""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

CURRENT = 0
STALE = 1


def encode(frame: Frame) -> bytes:
    """The tag alone, or the tag, then the `Stale` as JSON."""
    if isinstance(frame, StaleVariant):
        return tagged(STALE, json(frame.stale))
    return tagged(CURRENT)


def decode(data: bytes) -> Frame:
    """A frame out of its payload: the tag, then the `Stale`'s JSON
    where it is `stale`. A tag that is neither of this frame's two is
    `unexpected_tag`."""
    tag, rest = split_tag(data)
    if tag == CURRENT:
        return "current"
    if tag == STALE:
        return StaleVariant(stale=value_of(Stale, rest))
    raise DecodeError("unexpected_tag", tag)
