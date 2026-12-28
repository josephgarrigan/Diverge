"""What every protocol is spoken over: one WebSocket, nine-byte frames,
scopes and channels, credits and cancels, the handshake, and how a
type becomes a payload's bytes and comes back out.

One WebSocket, every message one BINARY frame with a nine-byte header
(`frame`); the connection either end may hold, accepted or dialled
(`connection`); how every stream is paced one frame ahead by its reader
(`credit`); how what runs in a scope is stopped (`cancel`); how a type
becomes a payload's bytes and comes back out (`encode`, `decode` and
`postcard`); and the two frame-level halves, `client`, which mints
scopes and channels and routes what answers them, and `server`, which is
told about scopes and answers inside them, each built on a connection
once its `handshake` (each end's token, the connector's first) is done,
and sealed (`seal`). None of it names an endpoint: the civilization, the
provider and the container proxy each define their own request
vocabulary on top of this and nothing here knows which it is carrying.

The Rust's `proxy`, the client half held through an app's native side
for a page that holds no socket, has no Python counterpart: a Python
program holds its socket itself.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        cancel as cancel,
        client as client,
        connection as connection,
        credit as credit,
        decode as decode,
        encode as encode,
        frame as frame,
        handshake as handshake,
        postcard as postcard,
        seal as seal,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            "cancel",
            "client",
            "connection",
            "credit",
            "decode",
            "encode",
            "frame",
            "handshake",
            "postcard",
            "seal",
            "server",
        ),
    )
