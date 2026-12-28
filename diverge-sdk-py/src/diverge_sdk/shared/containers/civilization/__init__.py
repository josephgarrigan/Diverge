"""A civilization connection the container's program opened, carried to the
caller.

A program in a container is a client of the civilization, and the civilization
lives with the caller. The program dials its proxy on the loopback's
`/civilization` and speaks the civilization protocol on it as a client speaks it to
the civilization (scopes, channels, every endpoint) and the provider carries
every such connection out as a PAIR of channels, one per direction,
correlated by a `request.Civilization` each carries, exactly as it carries a
`postgres` connection:

- The provider opens a channel on the scope with the id it minted. What
  comes back on it is everything the CIVILIZATION says: the server frames of
  the connection, as `server.Frame`s; its finish is the civilization closing
  the connection, and an empty finish is the caller declining to
  connect.
- The caller opens a channel quoting the same id. What comes back on it
  is everything the PROGRAM sends: the client frames of the connection,
  as `client.Frame`s; its finish is the program's socket ended.

A connection is two channels because only a responder can end a
channel, and a connection has to be endable from both sides. A caller
that has taken the provider's half owes it its own half, or a finish on
the provider's channel; the proxy holds the program's frames until the
caller's half arrives.

The civilization serves every connection under the permissions the
container's program declared at its registration, and no credential
passes: the proxy is the trust boundary, and an `Auth` frame is the one
frame of either side that neither `client.Frame` nor `server.Frame`
has. A program may hold any number of civilization connections, each a pair,
in parallel; nothing is parsed between the ends.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        request as request,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'request', 'server', ))
