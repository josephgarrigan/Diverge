"""Beginning the server's work on an agent container.

Split by who SENDS: `client` is the server's traffic, `server` the
proxy's.

The scope a begin opens is the CONNECTION's life. It is the server's
first act, once, and it carries the arguments (the image's, a JSON
value, handed over here and never again), the template's id, which
record of that template the container is, and the image the container
runs, which the server supplies, and nothing else: what it opens is the
place channels go, and a container that holds its arguments. The proxy
answers `Begun` on channel `0` once the container's server has taken
them (carrying what the server declared in return, the dependencies for
the provider to have deployed and the permissions for it to have
registered, see `server.response.Registered`) and then the agent's
conversation there, every chunk, for as long as the connection lives;
the finish is the proxy ending.

# Channels go both ways here

The proxy opens them for everything the container asks of the world
outside: its database connections, its civilization connection, its tool
calls outward. The server opens them for the family's own exchanges
(its queue) and for its half of each database connection and of each
civilization connection. Same scope, opposite directions, and neither side's
channel numbers mean anything to the other."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
