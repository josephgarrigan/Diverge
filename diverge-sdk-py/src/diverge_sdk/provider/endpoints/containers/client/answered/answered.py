"""How one kind of client-opened channel is read."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from typing import Generic, Literal, TypeAlias, TypeVar

__all__ = ["Answered", "Item", "Refusal"]

T = TypeVar("T", covariant=True)
R = TypeVar("R", covariant=True)


@dataclass(frozen=True, slots=True)
class Item(Generic[T]):
    """What a frame carries when the exchange is going well: the Rust's
    `Ok` of `Answered::decode`."""

    item: T
    """The item."""


@dataclass(frozen=True, slots=True)
class Refusal(Generic[R]):
    """What the provider says when it will not, or cannot, go on: the
    Rust's inner `Err` of `Answered::decode`. This package's
    `shared.error.Error`, an MCP `ErrorData`, or never for a channel that
    has no such frame."""

    refusal: R
    """The refusal."""


Answered: TypeAlias = Callable[[bytes], "Item[T] | Refusal[R] | Literal['too_large']"]
"""How one kind of client-opened channel is read: what a frame on it
decodes to, and what ends it.

The Rust's trait, implemented by a marker type per answer; here the one
function each marker's `decode` is, so that `ChannelStream` and `unary`
can be written once and read every channel. It takes the whole payload
(the bytes after the frame header) and answers the `Item`, or the
provider's `Refusal` (which ends the channel from this end's point of
view); a payload that would not parse raises (its `DecodeError`), the
Rust's outer `Err`. `"too_large"` is the refusal that what there was to
answer with is over `MAX_VALUE_SIZE`, the same whatever the exchange."""
