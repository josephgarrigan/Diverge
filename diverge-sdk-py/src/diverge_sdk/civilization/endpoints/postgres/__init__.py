"""The database: the one Postgres the civilization serves into its
containers.

Something inside a container dials Postgres, and the connection is
carried out to the civilization as the provider protocol's
`postgres` states, a pair of
channels per connection, raw. The civilization is the end that holds the
database - the provider's
`PostgresDialer` is its
part - and it answers each connection's handshake itself, performs
its own toward the one database of the compartment it reaches, as
that compartment's role, and relays everything after unread; the
Postgres server is the same for every container, and the civilization
keeps its own records on it too. Which
server is the civilization's `Mode`, and the
mode is the civilization's CONFIGURATION, read when it starts: LOCAL, a
Postgres the civilization runs itself, beside it; or REMOTE, one the
civilization dials at a URL its configuration gives. `get` answers the
mode; `list` lists the container connections open through
the database now; `compartments` are what those connections
reach. Nothing on this wire changes the mode: a civilization
that is to serve another database is configured and started again,
and what the old database holds stays there.

# What a container sees

Nothing of this. A container's driver dials its own proxy, on the
port of one of its three
scopes, as the
compartment's owner
or as a role of the
compartment's own, by the user its startup message names; which
Postgres is behind that is the civilization's to decide, and the mode
changes nothing the container is told.

# Three compartments per container

What a connection reaches is one compartment: one login role and
one database of the same name on the civilization's Postgres server,
owned by the role, made at the first connection that names it.
Which compartment is the database whose
port the driver dialled - `instance`, the container's own; `template`, its
template's; `image`, its image's - and the civilization's alone to
resolve: see `compartments`, which also lists them, tags them and
deletes them. The role owns its database and the database's
`public` schema, so an unqualified table name lands in `public` and
resolves there; inside its database the compartment may make
schemas of its own and the extensions Postgres marks trusted. No
other role may connect to the database, and the connection is to
that one database alone, so no one connection reaches two
compartments; the role is a member of nothing, so no `SET ROLE`
reaches further.
The container holds no credential: its driver is asked no password,
and the civilization authenticates toward the database for it, from the
run scope the connection arrived on. `instance` from a
tool whose image's `scope` is `template` is refused in Postgres's
own words for a database that does not exist.

# The URL is never answered whole

A remote mode's URL may carry a password, and the civilization keeps it; a
get answers the URL with the password taken out, as the providers'
credentials are never
answered."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .connection import *  # noqa: F403
from .container import *  # noqa: F403
from .mode import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        compartments as compartments,
        get as get,
        list as list,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("compartments", "get", "list",))
