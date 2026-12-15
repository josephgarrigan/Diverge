"""Uploading files into a tool's container.

A client opens the scope saying what is coming (one file at a path, or a
directory of named files at a path) and the daemon asks for each file's
content on a channel of its own; the client answers each in pieces and
finishes it, and when every channel has finished the daemon answers once
that the files are in place, that no tool is the one named, forbidden, or that it
failed, and the scope finishes. Each file lands whole, every parent
made, replacing what was at its path and touching nothing else; a
content channel that ends in an error abandons that file, and the answer
is the error. A tool whose container is not running is deployed for the
operation, and held up while it runs; a tool that mounts its agent's
files brings its agent's container up with it, and such a tool its
agent then has no longer is `not_found`. Nothing else about the
tool changes.

The content travels on channels the daemon opens, since only a responder
can end a channel: the client could not say which piece was its last.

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
