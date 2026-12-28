"""Copying a file or a directory out of a tool's container into an agent or a tool, without the client in between.

A client names a tool, a path in it, and a `civilization.transfer.Destination`;
the civilization copies what is at the path (a file, or every file under a
directory) to the destination on its own connections, and answers once that it
landed, that no tool is the one named or nothing is at the path, that the
destination names an agent or a tool that is none, forbidden, or that it failed,
and the scope finishes. The bytes never reach the client. What lands where is
the destination's to say. A tool whose container is not running is deployed for
the operation, and held up while it runs. Nothing else about the tool changes.
An agent or a tool the destination names that is not running is started and held
the same way.

Split by who SENDS, as everywhere else: the question is in `client`,
the answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
