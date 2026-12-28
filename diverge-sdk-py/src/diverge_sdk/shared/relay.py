"""Where a request is served."""

from __future__ import annotations

from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId

__all__ = ["Relay"]

Relay = list[CivilizationId]
"""Where a request is served: through other civilizations, by the IDs of this
civilization's records of them, and of each next civilization's records in turn.
Every request carries this as an optional member, `relay`, an array of
IDs; absent or empty, the request is served by the civilization it was sent
to. A civilization that reads a request with `relay` takes the first ID off,
judges that the caller may relay to that record (the civilizations grant's
`relay` reaching it, and nothing else), and puts the request on a
connection to the remote, one of those it keeps to the record, as the
account the record names, with the rest as its `relay`, carrying
every frame both ways until the remote finishes. The remote judges the
next ID, and then the request itself, as that account's: nothing of the
client the civilization read it from goes with it. The requests a civilization
reads off one connection for one remote are put there in the order it
read them, and read there in that order. The remote's scope ends with
the request: when the remote finishes it, when the client cancels it,
and when the client is gone; the connection goes on carrying whatever
else is on it. A relay the
civilization will not make is answered as the request's own `forbidden` or
`error`."""
