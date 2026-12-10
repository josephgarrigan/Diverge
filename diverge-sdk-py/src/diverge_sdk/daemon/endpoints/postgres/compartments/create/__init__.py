"""Making a compartment before any connection has. One request, one
answer. A client names a compartment; the daemon answers that it is
made, that it was there already, that what it would be of is not
there, forbidden, or that it failed, and the scope finishes.

A compartment is otherwise made by the first connection that names it
— see `compartments`. This makes one early, exactly as that connection
would: its record, its role and its database. The rules, in order:

1. `Forbidden` with no `create` grant at all.
2. A compartment on record already is `Exists`, or `Forbidden` where
   the grants do not reach it; nothing changes.
3. `NotFound` where what the compartment would be of is not there: an
   `instance`'s agent, tool or dependency tool; a `template`'s
   template — an agent's or a tool's that is not deleted, a dependency
   template's body; an `image` no template there is contains. What it
   is of is also what states its kind.
4. `Forbidden` where the grants do not reach it, judged as the
   compartment it would be: with no tag, since it has none yet. A
   grant that reaches by tag alone reaches no compartment unmade.
5. Else `Created`.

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
