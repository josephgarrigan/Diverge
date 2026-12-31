"""An interactive shell in an agent's container, on a terminal.

A client names an agent and the terminal's size; the civilization starts a
shell on a terminal in the container and sends what it prints, as
`terminal` states it, until
the shell ends - then how it ended, and the finish; or answers that
nothing is the one named, unauthorized, or that it failed, and
finishes. The terminal is the scope: while it is open the client
writes the shell's stdin and sets its size on channels, at any time,
and its close - or the client gone - kills the shell. An agent's container that is not running is started for the terminal - with every tool the agent is served, any one of which failing to deploy fails the start and the request with it - and held up while it is open.
Split by who SENDS: the request and the channels are in `client`,
the output in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
