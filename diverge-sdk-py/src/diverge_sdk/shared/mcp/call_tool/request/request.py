"""Asking for a tool to be run."""

from __future__ import annotations

from mcp_types import CallToolRequestParams

from diverge_sdk.wire.decode import value_of

from ..._json import dump

__all__ = ["Request", "encode", "decode"]

Request = CallToolRequestParams
"""The name of a tool and what to call it with: MCP's `tools/call`
params, as `mcp_types` defines them.

What an argument means belongs to the tool, and nothing between here
and it looks. The name is matched by the server that offered it. The
Rust wraps rmcp's type only to give it the codec beneath; here the
type is MCP's own and the codec sits beside it."""


def encode(request: Request) -> bytes:
    """Its JSON, as rmcp writes it, and nothing in front of it: the tag
    that says which request this is belongs to whichever frame carries
    it."""
    return dump(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON. There is no tag to be unknown and no
    empty case: no bytes at all is a JSON document that ended too early,
    the `body` `DecodeError`."""
    return value_of(CallToolRequestParams, data)
