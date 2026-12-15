"""Downloading a file or a directory out of a tool.

A client names a tool and a path in it; the daemon sends what is
there (a file, or every file under a directory) one `daemon.download`
chunk at a time, each a piece of one file with the file's path relative
to what was asked for, and finishes; or answers that no tool is the one named or
nothing is at the path, forbidden, or that it failed, and finishes.
A tool whose container is not running is deployed for the
operation, and held up while it runs; a tool that mounts its agent's
files brings its agent's container up with it, and such a tool its
agent then has no longer is `not_found`. Nothing else about the
tool changes.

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
