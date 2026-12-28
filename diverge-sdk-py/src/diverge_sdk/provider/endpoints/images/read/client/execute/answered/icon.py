"""An icon's answer, read."""

from __future__ import annotations

from typing import Never

from diverge_sdk.shared.containers.icon.response import frame as response

from ......containers.client.answered.answered import Item, Refusal

__all__ = ["Icon"]


def Icon(payload: bytes) -> Item[response.Frame] | Refusal[Never]:  # noqa: N802 - the Rust's marker
    """The one frame of an icon's channel, whole: the file's bytes, that
    the image ships no such icon, an error, or that the file is too
    large. It has no refusal: each of the four is an answer, and a caller
    that carries the answer on, as a civilization does, carries it as it
    came."""
    return Item(response.decode(payload))
