"""One piece of a connection's traffic."""

from __future__ import annotations

from diverge_sdk.wire.decode import content

__all__ = ["Frame", "encode", "decode"]

Frame = bytes
"""pgwire, as one side wrote it, on its way to the other.

One type for both halves of a connection: what the database said on the
provider's channel, what the container wrote on the caller's. Opaque,
for the reason the whole conduit is: it is never parsed, so TLS
negotiation and every protocol extension cross untouched. And a stream
rather than a message: a Postgres message larger than one frame simply
spans several, and both ends reassemble, as they would from a socket.
No tag: once a channel is open its kind is settled."""


def encode(frame: Frame) -> bytes:
    """Straight through: pgwire arrives as bytes and leaves as the same
    bytes, which is the whole of what a tunnel promises."""
    return bytes(frame)


def decode(data: bytes) -> Frame:
    """The bytes, kept. Decoding pgwire would mean parsing it, which is
    the one thing a tunnel promises not to do."""
    return content(bytes(data))
