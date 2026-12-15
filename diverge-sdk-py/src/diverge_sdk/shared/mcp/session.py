"""Which MCP session an exchange toward a tool container belongs to.

A tool container's proxy holds one MCP session to the container's
server per caller: each opened by an `initialize` whose `_meta` carries
the caller under `KEY`, so the server knows from the session's first
message who is on the other end, and whatever the server sends on a
session (a notification) reaches that caller alone. So every exchange
the caller's side sends toward a tool container names its session: the
`Caller`, as the daemon attests it.

The rules:

1. A `Sessioned` request is one JSON object:
   `{"session": <the caller>, "params": <the request's own JSON>}`,
   `params` absent when the request has no bytes of its own (the
   notifications request and the close).
2. Two callers are one session when their `key`s are one: an agent by
   its template and its index, a client by its issuer, its subject and
   its scope, a tool by its template, its owner and its scope (one
   connect scope, one session). The image and the
   name are not the session's, so an agent renamed keeps its session.
3. Only the exchanges toward a tool container carry a session. An agent
   container's own asks, which reach the daemon and not a tool, carry
   the bare request as before.
4. A session ends when its caller's side closes it (`close_session`):
   when the one connect scope a client's or a tool's session was minted
   for ends, and when the agent a session belongs to is deleted. The
   proxy holds the session no longer.
"""

from __future__ import annotations

import json as _json
from collections.abc import Callable
from dataclasses import dataclass
from typing import Any, Generic, TypeVar

from pydantic import ValidationError

from diverge_sdk.daemon.endpoints.daemons.id import parse as daemon_id
from diverge_sdk.daemon.key.owner import AgentVariant as OwnerAgent
from diverge_sdk.wire.decode import DecodeError, json_of

from .attestation.caller import CALLER, AgentVariant, Client, Public, ToolVariant
from .call_tool.request import request as call_tool
from .close_session.request import request as close_session
from .list_resources.request import request as list_resources
from .list_tools.request import request as list_tools
from .notifications.request import request as notifications
from .read_resource.request import request as read_resource

__all__ = [
    "Sessioned",
    "key",
    "Carried",
    "LIST_TOOLS",
    "LIST_RESOURCES",
    "CALL_TOOL",
    "READ_RESOURCE",
    "NOTIFICATIONS",
    "CLOSE_SESSION",
    "encode",
    "decode",
]

R = TypeVar("R")

_Caller = AgentVariant | Client | ToolVariant | Public


@dataclass
class Sessioned(Generic[R]):
    """A request with the session it belongs to."""

    session: _Caller
    """The caller whose session the request goes to."""
    request: R
    """The request."""


def key(caller: _Caller) -> str:
    """Rule 2: the session's identity. A daemon's ID is written as the
    64-bit number it spells, in decimal, as the Rust writes it."""
    if isinstance(caller, AgentVariant):
        return f"agent:{caller.template}:{caller.index}"
    if isinstance(caller, Client):
        return f"client:{caller.identity.issuer}:{caller.identity.subject}:{caller.scope}"
    if isinstance(caller, Public):
        return f"public:{caller.scope}"
    tool, scope = caller.tool, caller.scope
    owner = tool.owner
    if isinstance(owner, str):
        return f"tool:{tool.template}:template:{scope}"
    if isinstance(owner, OwnerAgent):
        return f"tool:{tool.template}:agent:{owner.agent.template}:{owner.agent.index}:{scope}"
    # Another daemon's tool calls no tool here, and is never a caller;
    # its key is its own all the same.
    remote = owner.daemon
    route = ".".join(str(daemon_id(hop)) for hop in remote.route)
    return f"tool:{tool.template}:daemon:{daemon_id(remote.daemon)}:{route}:{scope}"


@dataclass(frozen=True)
class Carried(Generic[R]):
    """A request a session can carry: its own bytes, and back from
    them."""

    params: Callable[[R], bytes]
    """The request's own bytes; empty for a request that has none."""
    from_params: Callable[[bytes], R]
    """The request read back from its own bytes."""


LIST_TOOLS: Carried[list_tools.Request] = Carried(list_tools.encode, list_tools.decode)
"""`tools/list`, whose bytes are its params as JSON."""
LIST_RESOURCES: Carried[list_resources.Request] = Carried(list_resources.encode, list_resources.decode)
"""`resources/list`, whose bytes are its params as JSON."""
CALL_TOOL: Carried[call_tool.Request] = Carried(call_tool.encode, call_tool.decode)
"""`tools/call`, whose bytes are its params as JSON."""
READ_RESOURCE: Carried[read_resource.Request] = Carried(read_resource.encode, read_resource.decode)
"""`resources/read`, whose bytes are its params as JSON."""
NOTIFICATIONS: Carried[None] = Carried(notifications.encode, notifications.decode)
"""The notifications request, which has no bytes."""
CLOSE_SESSION: Carried[None] = Carried(close_session.encode, close_session.decode)
"""The close, which has no bytes either: the session is the whole of
it."""


def encode(sessioned: Sessioned[R], carried: Carried[R]) -> bytes:
    """Rule 1, written: the session, then the request's own bytes as
    `params` where it has any."""
    params = carried.params(sessioned.request)
    out = b'{"session":' + CALLER.dump_json(sessioned.session, by_alias=True)
    if params:
        out += b',"params":' + params
    return out + b"}"


def decode(data: bytes, carried: Carried[R]) -> Sessioned[R]:
    """Rule 1, read: the object, then the request from its `params`,
    `null` when absent, which the notifications request ignores and a
    list reads as no params. Anything else is the `body`
    `DecodeError`."""
    envelope: Any = json_of(data)
    if not isinstance(envelope, dict) or "session" not in envelope:
        raise DecodeError("body")
    members: dict[str, Any] = envelope  # type: ignore[assignment]
    try:
        session = CALLER.validate_python(members["session"])
    except ValidationError as cause:
        raise DecodeError("body") from cause
    params = _json.dumps(members.get("params"), separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    try:
        request = carried.from_params(params)
    except DecodeError:
        raise
    except (ValidationError, ValueError) as cause:
        raise DecodeError("body") from cause
    return Sessioned(session=session, request=request)
