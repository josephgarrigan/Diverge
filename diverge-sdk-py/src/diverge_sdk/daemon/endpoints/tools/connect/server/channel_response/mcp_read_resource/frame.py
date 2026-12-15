"""The frame, aliased: the exchange's own frame, see
`shared.mcp.read_resource`, under this scope's path."""

from __future__ import annotations

from diverge_sdk.shared.mcp.read_resource.response.frame import FRAME, Frame, decode, encode

__all__ = ["Frame", "FRAME", "encode", "decode"]
