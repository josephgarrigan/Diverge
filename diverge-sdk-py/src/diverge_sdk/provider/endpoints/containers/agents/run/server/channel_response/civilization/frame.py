"""What a server's response frame carries on a civilization channel.

One client frame the program sent on the connection, on its way to the
civilization. See `shared.containers.civilization.client.Frame`.

The shared frame, under this scope's path: the path says this scope's
answer lives here, and it does, rather than naming somewhere else and
hoping a reader follows."""

from __future__ import annotations

from diverge_sdk.shared.containers.civilization.client.frame import (
    Frame,
    Auth,
    Request,
    ChannelRequest,
    ChannelResponse,
    ChannelResponseFinish,
    Credit,
    encode,
    decode,
)

__all__ = [
    "Frame",
    "Auth",
    "Request",
    "ChannelRequest",
    "ChannelResponse",
    "ChannelResponseFinish",
    "Credit",
    "encode",
    "decode",
]
