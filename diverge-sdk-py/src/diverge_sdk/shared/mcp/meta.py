"""The one key the civilization sets under `_meta`, and as the header of a
frontend request and of an API request: who is on the other side.

One key, `KEY`, one JSON object (the caller, or the tool) set by
`attest` on a `_meta` the civilization forwards or relays. A request carries
the caller: an agent of this civilization's, with its image, whichever way
the agent called; the identity this civilization authorized, and nothing
more, when an account called by a frontend request or an API request; a
tool of this civilization's, when its container did. An answer carries
the tool, with its image and its template. An agent's chunks carry the
agent, as the caller it is. The civilization's stamp replaces whatever
arrived, either way: a stamp from outside is not trusted.
"""

from __future__ import annotations

import json as _json
from typing import TYPE_CHECKING, Any, Protocol

if TYPE_CHECKING:
    from .attestation.attested import Attested
    from .attestation.caller import Caller

__all__ = ["KEY", "attest", "header", "attest_request"]

KEY = "diverge.network"
"""`diverge.network`: the one key, whose value is the `Caller` on a
request and the `Tool` on an answer (`{"kind":...,...}`, the kind
naming which it is)."""


def _value(attestation: Attested) -> Any:
    from .attestation.attested import json_value

    return json_value(attestation)


def attest(meta: dict[str, Any], attestation: Attested) -> None:
    """Set `KEY` on `meta` to `attestation` (the caller or the tool, see
    `Attested`). A value already under it is replaced, so that nothing
    under it attests what the civilization did not; every other key stays as
    it was sent."""
    meta[KEY] = _value(attestation)


def header(caller: Caller) -> str:
    """The value of the `diverge.network` header the civilization sets on a
    frontend request and on an API request: the caller as JSON, every
    character outside ASCII written as a `\\uXXXX` escape (a surrogate
    pair beyond the basic plane), so the value is a valid HTTP header
    value and parses to the same `Caller` as the `_meta` value does."""
    return _json.dumps(_value(caller), separators=(",", ":"), ensure_ascii=True)


class _Params(Protocol):
    meta: Any


def attest_request(params: _Params, attestation: Attested) -> None:
    """`attest` on a request's params (any MCP request params with a
    `meta`, written `_meta`), whose `_meta` is made when the request
    carried none."""
    meta: dict[str, Any] | None = params.meta
    if meta is None:
        meta = {}
        params.meta = meta
    attest(meta, attestation)
