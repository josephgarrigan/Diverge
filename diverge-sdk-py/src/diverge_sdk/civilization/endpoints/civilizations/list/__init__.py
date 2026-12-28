"""Listing the remote civilizations this civilization has records of. A client asks
for them, narrowed — by ID, by the remote's issuer, by creator, by
tags, by when they were added, by whether this civilization holds a
connection to one now — and the civilization sends one response each, by ID,
then the word that the list is whole, and keeps the scope open: each
record added, changed — its fields, its tags, its connection coming
and going — or removed, until the client cancels, the one channel it
opens on the scope. A count keeps the list to the first that many that
match.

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
