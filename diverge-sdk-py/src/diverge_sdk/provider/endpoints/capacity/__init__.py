"""Asking a provider how much the caller may still use.

One question, one answer: a client asks, a provider says three numbers of bytes
(the room in the client image store, and the memory and the overlay disk a
container run could still reserve) and the scope finishes. Shaped as `info` is:
an empty request, one JSON response, no failure defined.

Each number is the most of its resource THIS CALLER could use up as of
the instant the provider answers, as the provider allots it. The
numbers are facts about an instant, not reservations: nothing is set
aside by answering, and a request that relies on one is answered on its
own terms.

Every member is sent; not every member is read: a member whose
resource the provider's `Capabilities` do not hold out carries any
number, and a caller does not read it.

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
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
