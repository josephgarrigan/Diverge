"""The frame-level server: the half that is told about scopes and answers
inside them.

What a civilization or a provider written in this language holds for every
connection a client makes. It takes a `Connection` whose handshake is
done (accepted or dialled, since which end dialled is a fact about the
transport) and yields the scopes the far end opens, each with the bytes
that opened it and nothing decoded: which request vocabulary those
bytes are in is the protocol's to know, not this half's.

`session.Session` is a connection: it takes one, reads it, and yields
the scopes a client opens on it, as `received.Received` things. A
`scope_handle.ScopeHandle` is one of those scopes: what was asked, the
channels the client opens inside it, and the channels this end opens
back. The reading is all in the first and the writing is all in the
second. `channel.Channel` is what a scope gets back when it opens one;
`answer` and `answers` read what comes back on it; and `verdict` is the
first word on whether a scope was served. `listen` is a host for all of
it: WebSocket upgrades accepted and handshaken as the connectee.

The rules of a cancel at this end (`wire.cancel`, rules 3 to 7): a
session asks of every channel request whether it is a cancel before it
counts room for it, acts on it where it arrives, finishes what it stops
exactly once, and sends no cancel of its own.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        answer as answer,
        answers as answers,
        channel as channel,
        listen as listen,
        received as received,
        scope_handle as scope_handle,
        session as session,
        verdict as verdict,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__, ("answer", "answers", "channel", "listen", "received", "scope_handle", "session", "verdict")
    )
