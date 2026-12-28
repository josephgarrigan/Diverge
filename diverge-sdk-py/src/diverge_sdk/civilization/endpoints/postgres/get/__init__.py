"""Reading which database the civilization serves. One request, one answer. A
client asks; the civilization answers with its `Mode` — local, or remote
with the URL, its password taken out — as its configuration gave it,
or that it failed, and the scope finishes. There is exactly one
database, so the request names nothing.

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
