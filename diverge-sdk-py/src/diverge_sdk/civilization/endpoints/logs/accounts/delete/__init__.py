"""Deleting accounts' logs, from the oldest entry on. One request, one
answer. A client names accounts, and perhaps how far; the civilization
answers how many entries went, and how many stayed, that some of the
accounts are none, unauthorized, or that it failed, and the scope
finishes. The accounts stay, and so does every number their logs have given: the next entry
of each is numbered past them all.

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
