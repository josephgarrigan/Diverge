"""Deleting an account. One request, one answer. A client names an
account; the civilization answers that the account is gone - every
connection a client had as it closed - that no account is the one
named, unauthorized, or that it failed, and the scope finishes. A credential the account accepted is
accepted by no account from then on, unless another does; what the
account created keeps its creator.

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
