"""Listing the container connections open through the database, and
keeping the list. One request, a stream kept open. A client asks; the
civilization sends one `Connection` per container connection open through
the database it serves now, oldest opened first, then the word that
the list is whole — at once, when none is open — and from then on each
connection added as it opens and removed as it closes, until the
client cancels, the one channel it opens on the scope. It is what a
client reads to know what is on the database now, and keeps reading.
There is no filter and no count: the list is whole, and short.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the civilization answers, so the answer is in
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
