"""Postcard as the provider protocol speaks it.

Most of the provider's requests and many of its answers are postcard:
no field names, every length and integer above a byte a varint, an enum
its variant's INDEX, written in the order the type declares its
members. `wire.postcard` holds the format; this adds what the
provider's types use beside it (raw fixed-size bytes, single signed
bytes, maps) and the two ways a payload is read whole. Not a barrel's:
every frame that speaks postcard imports it by path, as a Rust frame
calls `postcard`.

The rules serde's postcard follows, and so this:

1. `u8` and `i8` are one byte as it is; every wider unsigned integer, a
   length, a count and an enum's index is an unsigned LEB128 varint; a
   wider signed integer is zigzagged first.
2. `bool` is one byte, `0` or `1`; `Option` a `0`, or a `1` and the
   value.
3. A string, a `Vec<u8>` and any sequence lead with their length as a
   varint; a fixed array, a tuple and a struct do not.
4. A unit variant is its index alone; a variant with content, the index
   and the content.
5. `f32` and `f64` are their IEEE bytes, little-endian.

Rust's `postcard::from_bytes` reads a value off the front of its bytes
and leaves whatever follows unread, so `decode` does too: a payload
with bytes after its value is read, not refused.
"""

from __future__ import annotations

from collections.abc import Callable, Iterable
from typing import TypeVar

from diverge_sdk.wire import postcard
from diverge_sdk.wire.decode import DecodeError
from diverge_sdk.wire.decode import value as whole

__all__ = ["PostcardError", "Reader", "Writer", "encode", "decode"]

T = TypeVar("T")
K = TypeVar("K")
V = TypeVar("V")

PostcardError = postcard.PostcardError


class Reader(postcard.Reader):
    """`wire.postcard.Reader`, with the provider's extra forms."""

    __slots__ = ()

    def raw(self, count: int) -> bytes:
        """`count` bytes as they are, with no length in front: a fixed
        array."""
        return self._take(count)

    def i8(self) -> int:
        """One byte, signed."""
        byte = self.u8()
        return byte - 256 if byte >= 128 else byte

    def map(self, key: Callable[[postcard.Reader], K], value: Callable[[postcard.Reader], V]) -> list[tuple[K, V]]:
        """A varint count, then that many key and value pairs."""
        return [(key(self), value(self)) for _ in range(self.varint())]


class Writer(postcard.Writer):
    """`wire.postcard.Writer`, with the provider's extra forms."""

    __slots__ = ()

    def i8(self, value: int) -> Writer:
        """One byte, signed."""
        if not -128 <= value <= 127:
            raise ValueError(f"not an i8: {value}")
        self.u8(value & 0xFF)
        return self

    def map(
        self,
        entries: Iterable[tuple[K, V]],
        key: Callable[[postcard.Writer, K], object],
        value: Callable[[postcard.Writer, V], object],
    ) -> Writer:
        """A varint count, then every key and value pair."""
        listed = list(entries)
        self.varint(len(listed))
        for k, v in listed:
            key(self, k)
            value(self, v)
        return self


def encode(value: T, write: Callable[[Writer, T], object]) -> bytes:
    """`value` written by `write` into a fresh writer, as bytes."""
    writer = Writer()
    write(writer, value)
    return writer.finish()


def decode(data: bytes, read: Callable[[Reader], T]) -> T:
    """A value read off the front of `data` by `read`, what follows it
    left unread, as `postcard::from_bytes` reads; `data` over
    `MAX_VALUE_SIZE` is the `too_large` `DecodeError`, and bytes that are not the
    value are the `body` `DecodeError`, the postcard error its cause."""
    try:
        return read(Reader(whole(data)))
    except (PostcardError, ValueError) as cause:
        raise DecodeError("body") from cause
