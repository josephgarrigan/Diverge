"""What a client's channel response frame carries on an upload's
content channel: a piece of the file, or a failure. The provider
protocol's volume write content answer, since the exchange is the same:
see `provider.endpoints.volumes.write.client.channel_response.Frame`.
Named here rather than copied: the path says this scope's answer lives
here, and it does."""

from __future__ import annotations

from diverge_sdk.provider.endpoints.volumes.write.client.channel_response import Frame, decode, encode

__all__ = ["Frame", "encode", "decode"]
