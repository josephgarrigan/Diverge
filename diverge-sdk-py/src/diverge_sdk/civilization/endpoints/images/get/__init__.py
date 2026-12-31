"""Getting one image in a Store of the civilization's. One request, one
answer. A client names a provider and a digest; the civilization answers
with the image as a list would report it, that there is none,
unauthorized, or that it failed, and the scope finishes.

The rules:

1. **Read from what the civilization holds**, as a
   `list` is: the listing of its Store the civilization
   keeps for each connected provider. The provider is not asked.
2. **Not found** is a provider the civilization keeps no record of, or a
   Store whose listing holds no image of the digest.
3. **A failure** is a provider that is not connected now, that has
   no Store, or whose listing failed: the civilization could not look. A
   listing still arriving is waited for.
4. **What it is not.** It answers the list's row and nothing of the
   image itself: `read` does that.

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
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
