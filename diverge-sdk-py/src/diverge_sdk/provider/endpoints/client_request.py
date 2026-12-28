"""Every request a client can open a scope with: the provider protocol's
table of tags as a type, the one place the values meet, and what each
request says of cancels."""

from __future__ import annotations

import importlib
from dataclasses import dataclass
from types import ModuleType
from typing import Any, Literal

from diverge_sdk.wire import cancel

__all__ = [
    "ClientRequest",
    "ClientRequestKind",
    "ClientRequestEncodeError",
    "ClientRequestEncodeErrorKind",
    "encode",
    "decode",
    "cancels",
]

ClientRequestKind = Literal[
    "containers_agents_run",
    "containers_tools_run",
    "images_list",
    "images_push",
    "images_merge",
    "images_publish",
    "images_delete",
    "images_read",
    "info",
    "capacity",
    "generation",
    "expose_url",
    "expose_run",
    "invalid",
]
"""A request's kind: the Rust variant's name in snake case, one per
request, in tag order, and `invalid`."""

ClientRequestEncodeErrorKind = Literal["json", "postcard"]
"""Which encoding a request failed in."""

_Format = Literal["json", "postcard"] | None

_Row = tuple[ClientRequestKind, str, _Format, bool]

_TABLE: tuple[_Row | None, ...] = (
    ("containers_agents_run", "containers.agents.run", "json", True),
    ("containers_tools_run", "containers.tools.run", "json", True),
    None,  # `2`: unused
    None,  # `3`: unused
    None,  # `4`: unused
    None,  # `5`: unused
    None,  # `6`: unused
    None,  # `7`: unused
    None,  # `8`: unused
    None,  # `9`: unused
    None,  # `10`: unused
    None,  # `11`: unused
    None,  # `12`: unused
    None,  # `13`: unused
    ("images_list", "images.list", None, True),
    None,  # `15`: unused
    None,  # `16`: unused
    ("images_push", "images.push", "json", True),
    ("images_merge", "images.merge", "postcard", False),
    ("images_publish", "images.publish", "postcard", True),
    ("images_delete", "images.delete", "postcard", False),
    ("images_read", "images.read", "json", True),
    ("info", "info", None, False),
    ("capacity", "capacity", None, False),
    ("generation", "generation", "json", False),
    None,  # `25`: unused
    None,  # `26`: unused
    None,  # `27`: unused
    None,  # `28`: unused
    None,  # `29`: unused
    ("expose_url", "expose.url", None, False),
    ("expose_run", "expose.run", "json", True),
)
"""The table: by tag, the kind, the request's package beneath
`provider.endpoints`, the encoding its request is written in (`None`
for one that has nothing to encode), and whether it has a
`client.channel_request` whose `CANCELS` says what is cancelled. The
modules are imported when a row is first used, so decoding one request
builds no other's models. The rules:

1. **A row's position is its tag.** Nothing else states the value, so
   no row is ever moved.
2. **An unused value is a row of `None`.** It holds the position, so
   every row after it keeps its tag, and a payload that leads with it
   is no request: `2` through `13`, `15`, `16` and `25` through `29` are
   unused, see the table in `provider.endpoints`.
3. **A request added takes the lowest `None` row**, before one past
   the last."""

_KINDS: dict[str, _Row] = {row[0]: row for row in _TABLE if row is not None}
"""Each request's row, by its kind."""


def _row(payload: bytes) -> _Row | None:
    """The row of the request a payload leads with: `None` for an empty
    payload, a tag past the table, and an unused value alike."""
    if not payload or payload[0] >= len(_TABLE):
        return None
    return _TABLE[payload[0]]


def _module(path: str, side: str) -> ModuleType:
    return importlib.import_module(f"{__package__}.{path}.client.{side}")


@dataclass(frozen=True, slots=True)
class ClientRequest:
    """The payload of a request frame, decoded: one kind per scope, in
    tag order, with `frame` the request's own frame; plus `invalid`, for
    something this version cannot read, whose `frame` is the payload
    verbatim (bytes), and which encodes back to exactly those bytes.

    This is the only place the tag values meet: each request states its
    own in its own module, and nothing else can see all of them at once,
    so this is what the table in `provider.endpoints` is a table OF, and
    what a provider dispatches on.

    DECODING CANNOT FAIL. A payload `decode` does not understand (an
    unknown tag, a body that will not parse, no bytes at all) becomes
    `invalid` rather than a failure, so a server always has a request to
    answer and a malformed one is a scope like any other. A server
    finishes the scope over it with nothing in front, which every
    executor reads as its own `unanswered`: thirteen endpoints have
    thirteen error vocabularies, and an invalid request names none
    of them. It carries no reason: a server that wants one has the bytes
    and can ask the specific request to decode them."""

    kind: ClientRequestKind
    """Which request."""
    frame: Any
    """The request's own `Frame`; for `invalid`, the payload's bytes."""


class ClientRequestEncodeError(Exception):
    """A request that could not be written. Named for the encoding rather
    than for the request, because nine requests share two of them
    and a kind per request would be nine names that mean the same
    failure (nine, because the other four use neither: they have
    nothing to encode). The encoder's own error is its cause."""

    kind: ClientRequestEncodeErrorKind
    """Which."""

    def __init__(self, kind: ClientRequestEncodeErrorKind) -> None:
        super().__init__(f"request did not serialize as {kind}")
        self.kind = kind


def encode(request: ClientRequest) -> bytes:
    """The request's own payload; `invalid`'s bytes as they arrived.
    Two ways to fail, because thirteen requests use two encodings
    between them, and four of the thirteen use neither: they have
    nothing to encode."""
    if request.kind == "invalid":
        return bytes(request.frame)
    _, path, form, _ = _KINDS[request.kind]
    module = _module(path, "request")
    try:
        return module.encode(request.frame)
    except Exception as cause:
        if form is None:
            raise
        raise ClientRequestEncodeError(form) from cause


def decode(data: bytes) -> ClientRequest:
    """Dispatch on the tag, and fall back to `invalid` rather than
    refusing. Each request is handed the WHOLE payload, tag included,
    because each checks its own tag. An unused value, `25` through
    `29`, is `invalid` as a tag past the table is."""
    row = _row(data)
    if row is None:
        return ClientRequest("invalid", bytes(data))
    kind, path, _, _ = row
    try:
        return ClientRequest(kind, _module(path, "request").decode(data))
    except Exception:
        return ClientRequest("invalid", bytes(data))


def cancels(payload: bytes) -> cancel.Cancels:
    """What each request says of cancels, by its payload: the table a
    connection carrying a provider's requests is opened with, at either
    end. See `wire.cancel`. The rules:

    1. A request is known by the tag its payload leads with, the one
       `ClientRequest` is decoded by; nothing else of it is read.
    2. A request that has a `client.channel_request` says so itself, in
       the `CANCELS` beside its frame, and this names it.
    3. Every other request (one that answers once, an unknown tag, an
       empty payload) has nothing that is cancelled."""
    row = _row(payload)
    if row is None:
        return cancel.NONE
    _, path, _, channelled = row
    if not channelled:
        return cancel.NONE
    table: cancel.Cancels = _module(path, "channel_request").CANCELS
    return table
