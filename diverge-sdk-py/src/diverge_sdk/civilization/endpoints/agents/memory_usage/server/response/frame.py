"""What a server's response frame carries for an agent's memory usage:
the answer every usage has, `civilization.usage.Frame`, with its adapter and
its codec, named here as the Rust names its alias."""

from __future__ import annotations

from diverge_sdk.civilization.usage.frame import FRAME, Frame, decode, encode

__all__ = ["Frame", "FRAME", "encode", "decode"]
