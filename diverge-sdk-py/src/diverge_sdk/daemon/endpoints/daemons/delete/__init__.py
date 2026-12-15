"""Deleting a remote daemon's record. Refused while something names it
as the daemon it is on — a tool of that daemon's an agent lists, or a
FUSE mount of a volume there, an agent's or a template's: those are
taken first. A connection held to it is dropped.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the daemon answers, so the answer is in
`server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
