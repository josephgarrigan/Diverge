"""Running one command in an agent's container, its output streamed.

A client names an agent and the command; the civilization runs it in the
container and sends its stream - stdout and stderr as they come, then
how it ended, as `exec` states it -
and finishes; or answers that nothing is the one named, unauthorized, or
that it failed, and finishes. The client's cancel, or the client
gone, kills the command. An agent's container that is not running is started for the command - with every tool the agent is served, any one of which failing to deploy fails the start and the request with it - and held up while it runs.
Split by who SENDS: the request and the cancel are in `client`, the
stream in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
