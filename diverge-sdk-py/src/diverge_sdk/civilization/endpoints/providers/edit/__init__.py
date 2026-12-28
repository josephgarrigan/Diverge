"""Editing a provider's record, by its identity: every member given
replaces the record's — an incoming record's IPs, and its
description. Its identity, its direction and an outgoing record's
address are not editable. Nothing an edit changes closes the
provider's connection, except `ips` that no longer admit the live
connection's source address — see the request,
`client.request.Frame`. One request, one answer, and the scope
finishes.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the civilization answers, so the answer is in
`server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
