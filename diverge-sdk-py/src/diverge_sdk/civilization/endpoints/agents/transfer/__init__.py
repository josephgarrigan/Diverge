"""Copying a file or a directory out of an agent's container into an
agent or a tool, without the client
in between.

A client names an agent of the caller's, a path in it, and a
`Destination`; the civilization
copies what is at the path - a file, or every file under a directory
- to the destination on its own connections, and answers once that
it landed, that no agent is the one named or nothing is at the path,
that the destination names an agent or a tool
that is none, unauthorized, or that it failed, and the scope finishes. The bytes never reach the client.
What lands where is the destination's to say. An agent's container that is not running is
started for the operation - with every tool the agent is served, any one of which failing to deploy fails the start and the request with it -
and held up until it finishes, when its idle time begins; one the
civilization has running anyway - a loop in it - is used as it runs, and
nothing else about the agent changes. An agent or a tool the
destination names that is not running is started and held the
same way.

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
