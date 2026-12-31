"""Downloading a file or a directory out of an agent.

A client names an agent of the caller's and a path in it; the civilization
sends what is there - a file, or every file under a directory - one
chunk at a time, each a piece of
one file with the file's path relative to what was asked for, and
finishes; or answers that no agent is the one named or nothing is at
the path, unauthorized, or that it failed, and finishes. An agent's
container that is not running is started for the operation - with
every tool the agent is served, any one of which failing to deploy
fails the start, and the operation with it - and
held up until it finishes, when its idle time begins; one the civilization has running anyway - a loop
in it - is used as it runs, and nothing else about the agent
changes.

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
