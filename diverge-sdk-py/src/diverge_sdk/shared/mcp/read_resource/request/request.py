"""Asking for a resource to be read."""

from __future__ import annotations

from mcp_types import ReadResourceRequestParams

from diverge_sdk.wire.decode import value_of

from ..._json import dump

__all__ = ["Request", "encode", "decode"]

Request = ReadResourceRequestParams
"""`resources/read`: MCP's params, the resource's URI, as `mcp_types`
defines them. The URI is the server's to interpret."""


def encode(request: Request) -> bytes:
    """Its JSON, as rmcp writes it, and nothing in front of it: the tag
    that says which request this is belongs to whichever frame carries
    it."""
    return dump(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON. There is no tag to be unknown and no
    empty case: no bytes at all is a JSON document that ended too early,
    the `body` `DecodeError`."""
    return value_of(ReadResourceRequestParams, data)
