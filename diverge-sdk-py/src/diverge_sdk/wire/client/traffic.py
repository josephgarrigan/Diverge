"""What a connection has carried, and what it has open."""

from __future__ import annotations

from dataclasses import dataclass

__all__ = ["Traffic", "Meter"]


@dataclass(frozen=True, slots=True)
class Traffic:
    """What one connection has carried since it was opened, as its
    `Handle` counts it: every frame this end wrote and every frame it
    read, whatever the frame (a request, a response, a channel's, a
    finish, a credit, a cancel), each counted once, with its own encoded
    length. The handshake's frames precede the handle, and are not among
    them.

    The four only grow. What a connection is carrying NOW is the
    difference between two readings, which is the reader's to take: this
    states totals, and no rate."""

    frames_in: int = 0
    """The frames this end has read."""
    frames_out: int = 0
    """The frames this end has written."""
    bytes_in: int = 0
    """The bytes of the frames this end has read."""
    bytes_out: int = 0
    """The bytes of the frames this end has written."""


class Meter:
    """One connection's counters, shared by the handle that writes and
    the router that reads: the `Registry` the two halves share holds it.
    The rules:

    1. **Read without waiting.** What the connection has carried, and
       whether anything is open on it, is asked exactly when a write is
       slow to leave. So every count here is a number read as it stands,
       and reading one waits on nothing.
    2. **A frame is counted where it passes**: outbound once the
       connection has taken it, inbound as it is read, decoded or not.
    3. **A scope is counted from its minting to its finish.** Up when
       this end claims the number; down when the router reads the
       scope's finish, or when the request that would have opened it
       never went out. A connection that ended keeps whatever it
       counted: nothing asks it again."""

    __slots__ = ("_frames_in", "_frames_out", "_bytes_in", "_bytes_out", "_scopes")

    def __init__(self) -> None:
        self._frames_in = 0
        self._frames_out = 0
        self._bytes_in = 0
        self._bytes_out = 0
        self._scopes = 0

    def read(self, size: int) -> None:
        """Rule 2: one frame of `size` bytes read."""
        self._frames_in += 1
        self._bytes_in += size

    def wrote(self, size: int) -> None:
        """Rule 2: one frame of `size` bytes written."""
        self._frames_out += 1
        self._bytes_out += size

    def opened(self) -> None:
        """Rule 3: a scope minted."""
        self._scopes += 1

    def closed(self) -> None:
        """Rule 3: a scope finished, or never asked for."""
        # Never below nothing: a finish for a scope counted out already
        # changes no count.
        if self._scopes > 0:
            self._scopes -= 1

    def traffic(self) -> Traffic:
        """The totals, as of now."""
        return Traffic(self._frames_in, self._frames_out, self._bytes_in, self._bytes_out)

    def scopes(self) -> int:
        """The scopes open, as of now."""
        return self._scopes
