"""Disconnecting an account. One request, one answer. A client names an
account and
the civilization closes every connection a client has as it, answering how
many it closed, or that no account is the one named, unauthorized, or
that it failed, and the scope finishes. The rules:

1. **Every connection** made as it is closed, whoever dialled it:
   a client's, and another civilization's that reaches this one as it.
2. **At once.** Each connection's session ends as when its socket
   drops: every scope it held is ended, and what they were doing stops
   as it would then.
3. **Not waited for.** The civilization answers once it has told every
   connection to close, so an account may disconnect itself.
4. **Nothing else changes.** The account stays as it is, and a client
   may connect as it again at once.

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
