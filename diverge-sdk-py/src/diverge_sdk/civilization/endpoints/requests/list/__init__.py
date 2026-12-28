"""Listing the requests made of the caller. A client asks, and the civilization
sends every request pending that is made of it, one response each,
oldest first, then the word that the list is whole, and keeps the scope
open: each request come to be made of the caller added, one answered,
taken back, or made of the caller no more removed, until the client
cancels, the one channel it opens on the scope. A count keeps the list
to the first that many. A request is answered by `respond`, from any
connection.

The rules:

1. **What is listed.** Every pending request the caller is one of those
   it is made of, as `create` states: one its `to` addresses that its
   creator's `request` grants, as they were at the create, reach. The
   caller is judged at every read, so one that comes to be addressed
   has the request added, and one that ceases to be has it removed.
2. **No grant.** Any account, any agent and any tool may list what is
   made of it. An account that is one no more is answered `forbidden`.
3. **Nothing kept for the caller.** The list is what is pending now: a
   request answered or taken back is removed, and listing again lists
   it no more.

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
