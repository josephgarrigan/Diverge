"""What a client's channel response frame carries on an upload's
content channel: a piece of the file, or a failure: see
`shared.containers.upload.Frame`.
Named here rather than copied: the path says this scope's answer lives
here, and it does."""

from __future__ import annotations

from diverge_sdk.shared.containers.upload import Frame, decode, encode

__all__ = ["Frame", "encode", "decode"]
