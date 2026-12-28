"""Where a scope's frames go, arranged before they arrive."""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass, field

from ..cancel import Cancels
from ..credit import Cancel, Ended, Kind, Post, Receiver, Window, receiver
from .traffic import Meter

__all__ = ["Registration", "Registry"]


@dataclass(slots=True)
class Registration:
    """One open scope, registered before its request is written: its two
    receivers, the channels this end opened in it, this end's room on
    what it sends there (see `wire.credit`), what its request says of
    cancels (see `wire.cancel`), and whether this end sent the scope's
    cancel.

    The Rust sends a `Registration` to its router over a queue, because
    the party that knows a scope is coming is the party about to open
    it; in one event loop the two halves share the `Registry` this is
    filed in, and the record is the registration itself. Both of a
    scope's receivers are registered together: there is no way to
    register half a scope."""

    response_receiver: Receiver[bytes]
    """Where the answers on channel `0` go."""
    request_receiver: Receiver[bytes]
    """Where the server's own channel requests go, whatever it numbers
    them."""
    cancels: Cancels
    """What the scope's request says of cancels."""
    channels: dict[int, Receiver[bytes]] = field(default_factory=lambda: {})
    """The channels this end opened, by this end's number, and where the
    server's answers on each go."""
    asked: Window = field(default_factory=Window)
    """This end's room for channel requests in the scope, which the
    server's credits fill."""
    answers: dict[int, Window] = field(default_factory=lambda: {})
    """This end's room on each channel the server opened, by the server's
    number."""
    cancelled: bool = False
    """This end sent the scope's cancel: nothing more is sent in it."""


class Registry:
    """Every scope open on one connection, by number, each with every
    channel this end opened inside it. The handle registers before it
    writes, and the router removes on a finish (a scope's finish removing
    the scope and every channel inside it, and ending its windows), which
    is also what makes a number free to mint again. What else the two
    halves share is here with it: the connection's counters, and the
    word that it is being closed."""

    __slots__ = ("_scopes", "_post", "meter", "closing")

    meter: Meter
    """The connection's counters: see `Meter`."""
    closing: bool
    """`True` once the connection is being closed (see
    `SocketHandle.close`): what the router and every send stop at."""

    def __init__(self, post: Callable[[int, int, Kind], None]) -> None:
        """A registry whose readers' credits are sent through `post`: the
        stream it names, and what it says."""
        self._scopes: dict[int, Registration] = {}
        self._post = post
        self.meter = Meter()
        self.closing = False

    def _receiver(self, scope: int, channel: int, requests: bool) -> Receiver[bytes]:
        def outbox(posted: Post) -> None:
            if not isinstance(posted, Cancel):
                self._post(posted.scope, posted.channel, posted.kind)

        return receiver(outbox, scope, channel, requests)

    def has(self, scope: int) -> bool:
        """Whether `scope` is open."""
        return scope in self._scopes

    def get(self, scope: int) -> Registration | None:
        """The registration of `scope`, if open."""
        return self._scopes.get(scope)

    def open(self, scope: int, cancels: Cancels) -> Registration:
        """Register a scope, its receivers and its room fresh, and what
        its request says of cancels."""
        entry = Registration(self._receiver(scope, 0, False), self._receiver(scope, 0, True), cancels)
        self._scopes[scope] = entry
        return entry

    def open_channel(self, scope: int, channel: int) -> Receiver[bytes] | None:
        """Register a channel in an open scope; `None` if the scope is
        not: a channel lives inside a scope, and nothing invents the
        scope to put it in."""
        entry = self._scopes.get(scope)
        if entry is None:
            return None
        opened = self._receiver(scope, channel, False)
        entry.channels[channel] = opened
        return opened

    def cancel_scope(self, entry: Registration) -> None:
        """This end sent the scope's cancel: it is marked so, and every
        window under it ends, so a send that waits fails `scope` and a
        later one is refused. The scope stays registered until its
        finish, which the server sends where the cancel arrives."""
        entry.cancelled = True
        entry.asked.end("cancelled")
        for window in entry.answers.values():
            window.end("cancelled")

    def close_scope(self, scope: int, why: Ended = "scope") -> None:
        """Remove a scope: end its receivers and its channels', and its
        windows."""
        entry = self._scopes.pop(scope, None)
        if entry is None:
            return
        entry.response_receiver.end()
        entry.request_receiver.end()
        for opened in entry.channels.values():
            opened.end()
        entry.asked.end(why)
        for window in entry.answers.values():
            window.end(why)

    def close_channel(self, scope: int, channel: int) -> None:
        """Remove one channel and end its receiver; the scope stays."""
        entry = self._scopes.get(scope)
        if entry is None:
            return
        opened = entry.channels.pop(channel, None)
        if opened is not None:
            opened.end()

    def close_all(self) -> None:
        """Remove every scope: the connection is gone."""
        for scope in list(self._scopes):
            self.close_scope(scope, "connection")
