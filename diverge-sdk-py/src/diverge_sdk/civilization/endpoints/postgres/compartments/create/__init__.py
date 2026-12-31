"""Making a compartment before any connection has. One request, one
answer. A client names a compartment; the civilization answers that it is
made, that it was there already, that what it would be of is not
there, unauthorized, or that it failed, and the scope finishes.

A compartment is otherwise made by the first connection that names
it - see `compartments`. This makes one early, exactly as
that connection would: its record, its role and its database. The
rules, in order:

1. `unauthorized`, `unauthorized_with_message` or
   `unauthorized_with_error`, where the caller's
   authorizer did not authorize it.
2. A compartment on record already is `Exists`; nothing changes.
3. `not_found` where what the compartment would be of is not there:
   an `instance`'s agent or tool; a `template`'s
   template - an agent's or a tool's that is not deleted; an
   `image` no template there is
   contains. What it is of is also what states its kind.
4. Else `Created`.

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
