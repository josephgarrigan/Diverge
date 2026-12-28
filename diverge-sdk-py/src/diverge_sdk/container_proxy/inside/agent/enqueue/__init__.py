"""`POST /enqueue`: one item for the run in progress, accepted.

The proxy sends the `request.Request` JSON while a run is open, one at a
time, of the run's own kind: chat (every chat message at the head of its
queue, in order, each under its key) to a chat run or one the program
asked for itself, and one structured decision to a run a decision
started. `204` is the item on the program's queue: chat taken at its
next seam as ONE user turn (with whatever else waits there) its parts
each under their own key; a decision taken as its own, echoed and
answered under its key. The `204` is the item's delivery: the proxy
answers every message of it `delivered` on it, and nothing waits for the
turn. The program answers at once, or holds the call until it can take
the item; the proxy sends nothing more meanwhile.

`409` `{"kind":"closed"}` is the run closed under the item (the run's
last look found the queue empty and ended it) and the one `409` the
program answers here: the proxy puts the item back at the front of its
queue and starts the next run on it. Any other `4xx` is the item refused
(content the program will not take, checked before it accepts anything)
and every message of it is answered with the error. A `5xx`, or no
answer, is the item the proxy's again, like a `409`; and so is a call
still unanswered when the run's stream ends, which the proxy lets go,
reading no answer sent after."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request",))
