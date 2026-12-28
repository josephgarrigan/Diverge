"""One server frame of the civilization connection, held."""

from __future__ import annotations

from .frame import Frame

__all__ = ["Owned", "as_frame", "scope"]

Owned = Frame
"""A `Frame` that owns its payload. In Rust the two differ, one
borrowing its payload from the message it arrived in and one holding
it; a Python `bytes` is always held, so the two are one type."""


def as_frame(owned: Owned) -> Frame:
    """The frame, as it goes on a wire: itself."""
    return owned


def scope(frame: Frame) -> int:
    """The scope the frame is on."""
    return frame.scope
