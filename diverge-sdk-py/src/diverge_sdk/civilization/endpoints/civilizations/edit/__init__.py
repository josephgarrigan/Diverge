"""Changing a remote civilization's record: its description and its address,
and nothing else. What it reaches and as whom — the remote, and our
account there — is its `CivilizationId` and never changes; reaching another
civilization is a delete and an add. An address that changes is where the
next connection is dialled: a connection dialled at the one before
carries what is open on it to its end, is used for something new only
where there is no other, and is closed once nothing is open on it — or
at once, where the `max` of the civilization's `connections` leaves no room
for another beside it.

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
