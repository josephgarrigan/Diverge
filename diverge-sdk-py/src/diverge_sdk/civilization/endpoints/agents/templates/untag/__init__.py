"""Taking tags off an agent template.

One request, one answer. A client names an agent template of its own by
its id and the tags to take off it; the civilization answers that the tags are
off it, that none is the one named, forbidden, or that it failed, and
the scope finishes. A tag it did not hold is not held still, and is not
a failure. A tag is a string of the caller's choosing, compared and not
read, as a name is; what one holds is a set of them, which its list item
reports.

Split by who SENDS, as everywhere else: the question is in `client`, the
answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
