"""Putting tags on an account.

One request, one answer. A client names an account and the tags to
put on it; the civilization answers that the tags are on it, that no
account is the one named, unauthorized, or that it failed, and the
scope finishes. A tag the account held already is held still, and is
not a failure. A tag is a string of the caller's choosing, compared
and not read, as a name is; what an account holds is a set of them,
which its list item reports.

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
