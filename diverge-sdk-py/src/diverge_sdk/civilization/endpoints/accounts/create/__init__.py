"""Creating an account. One request, one answer. A client gives the
account's identity, what it is for in words, and its
authorizer; the civilization answers
that the account is created, that the identity is an account's
already, that the authorizer is none the civilization has, unauthorized,
or that it failed, and the scope finishes. An authorizer that is a
tool is held from then on, as long as the account names it.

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
