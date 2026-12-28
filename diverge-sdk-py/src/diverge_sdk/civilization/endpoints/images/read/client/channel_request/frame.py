"""What a client's channel request frame carries on the civilization's read
scope."""

from __future__ import annotations

from diverge_sdk.provider.endpoints.images.read.client.channel_request.frame import CANCELS, Frame, decode, encode

__all__ = ["Frame", "CANCELS", "encode", "decode"]

# `Frame`: the provider's read channel requests, the same tags and the
# same bodies: `0` a manifest, `1` a blob, `2` the proof, `3` the
# cancel, `4` the image's DIVERGE.md, `5` to `7` its icons, `8`, which
# only a civilization acts on, to look no further, and `9` a blob's cancel.
# The same, here because this scope's channel requests live here.
