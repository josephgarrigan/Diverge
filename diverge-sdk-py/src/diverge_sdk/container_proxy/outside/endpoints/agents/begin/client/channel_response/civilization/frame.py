"""What a client's response frame carries on a civilization channel.

One server frame the civilization sent on the connection, on its way to the
program. See `shared.containers.civilization.server.Frame`. Named here because this module is real: the path says this
scope's answer lives here, and it does."""

from __future__ import annotations

from diverge_sdk.shared.containers.civilization.server.frame import (
    Frame as Frame,
    encode as encode,
    decode as decode,
)

__all__ = ["Frame", "encode", "decode"]
