"""Asking what resources there are."""

from __future__ import annotations

from pydantic import TypeAdapter

from mcp_types import PaginatedRequestParams

from diverge_sdk.wire.decode import value_of

from ..._json import dump

__all__ = ["Request", "REQUEST", "encode", "decode"]

Request = PaginatedRequestParams | None
"""`resources/list`: MCP's paginated params, or `None` for none,
written `null`. A request with no params and one with no cursor
differ to a server, so the absence is kept."""

REQUEST: TypeAdapter[PaginatedRequestParams | None] = TypeAdapter(PaginatedRequestParams | None)


def encode(request: Request) -> bytes:
    """Its JSON, as rmcp writes it, and nothing in front of it: the tag
    that says which request this is belongs to whichever frame carries
    it."""
    return b"null" if request is None else dump(request)


def decode(data: bytes) -> Request:
    """The request out of its JSON. There is no tag to be unknown and no
    empty case: no bytes at all is a JSON document that ended too early,
    the `body` `DecodeError`."""
    return value_of(REQUEST, data)
