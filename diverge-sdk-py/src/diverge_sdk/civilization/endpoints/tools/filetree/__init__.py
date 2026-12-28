"""Watching a tool's container's filesystem, whole.

A client names a tool; the civilization sends a snapshot of the container's
whole tree and then one frame per change, for as long as the scope lives, and
finishes when the client cancels or the tool's run ends; or answers that no tool
is the one named, forbidden, or that it failed, and finishes. The tree is the
provider protocol's `shared.filetree` stream. A tool whose container is not
running is deployed for the watch, and held up for as long as the watch is open.

Split by who SENDS, as everywhere else: the question and the cancel are
in `client`, the answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
