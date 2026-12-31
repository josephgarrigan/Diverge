"""Listing accounts. A client asks for the accounts, narrowed, and the
civilization sends every one that the request's filter lets through -
by identity, by whether a client is connected as it now, by creator,
by tags, by when it was created - one response each, oldest created
first, then the word that the list is whole, and keeps the scope open:
each account added, changed or removed, as the records and the
connections change, until the client cancels, the one channel it opens
on the scope. Each is the account, its authorizer, whether a client is
connected as it, its tags, when it was created and by whom. A count
keeps the list to the first that many that match. A request that says
nothing is every account. Where none matches, the list is whole at
once, and watched.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer is
in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
