"""A database connection the container opened, carried to the caller.

Something inside the container dials Postgres, on the listener of one
of its three scopes, and the database lives with the caller. The provider carries every such connection out as a
PAIR of channels, one per direction, correlated by the id each
carries:

- The provider opens a channel on the scope carrying a
  `request.Connect`: the id it minted, and the scope the container's
  driver chose by the port it dialed. What comes back on it is everything the DATABASE says, as
  `response.Frame`s; its finish is the database connection closed, and
  an empty finish is the caller declining to dial.
- The caller opens a channel quoting the same id alone, a
  `request.Postgres`. What comes back on it
  is everything the CONTAINER wrote, as `response.Frame`s; its finish
  is the container's socket ended.

A connection is two channels because only a responder can end a
channel, and a connection has to be endable from both sides: each side
finishes the one it answers on, and that finish IS the close. A caller
that has taken the provider's half owes it its own half, or a finish on
the provider's channel. A pool is a pair per connection, in parallel;
their frames interleave freely on the socket, and nothing is parsed.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('request', 'response', ))
