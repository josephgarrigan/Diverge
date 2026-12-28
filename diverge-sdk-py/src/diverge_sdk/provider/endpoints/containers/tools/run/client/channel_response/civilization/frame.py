"""What a client's response frame carries on a civilization channel.

One server frame the civilization sent on the connection, on its way to the program. See `shared.containers.civilization.server.Frame`.

The shared type under this scope's own path, because this module is
real: the path says this scope's answer lives here, and it does."""

from diverge_sdk.shared.containers.civilization.server.frame import Frame, decode, encode

__all__ = ["Frame", "encode", "decode"]
