"""Changing an account: a patch to its description and its
authorizer. One request, one answer.
A client names an account and a patch - see
`patch` - to its editable members; the
civilization applies it, whole or not at all, and answers that the
account is as the result states, that no account is the one named, that
the authorizer is none the civilization has, unauthorized, or that it
failed, and the scope finishes. An edit closes every connection a
client has as the account, so no request is put to the authorizer it
had before; a tool the account no longer names is let go.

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
