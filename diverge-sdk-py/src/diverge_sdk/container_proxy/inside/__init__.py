"""The proxy as the program inside a container dials it: one client
on the loopback.

Every container the provider runs carries one proxy beside its
own entrypoint, on the container's loopback at port `80`, and
that proxy is the container's whole way to the caller's world -
its tools, its database, the civilization itself. This
module is that proxy as one `Client`: the address hard-coded,
every feature a method, one constructor and nothing to connect or
close - each feature's session opens the first time it is used -
so no program inside a container names a port or a path.
The other face of the proxy - the WebSocket a provider opens into
it - is `outside`.

Built one feature at a time, as the proxy is. Today: MCP - the four
exchanges the proxy relays to the caller's servers, their methods in
`mcp.rs`, their notifications ignored, and `mcp_url` for a program
whose MCP client is not this crate's, an agent container's alone,
since a tool container makes no tool call outward - the civilization,
the whole of its protocol over one WebSocket at `/civilization`, in
`civilization.rs`, either kind of container's - Postgres, the caller's
database on the container's loopback, whose methods in `postgres.rs`
are the address and the URL the program's driver dials, one URL for
each of the container's three scopes - and, an agent container's
alone, a run of the program's own, asked for by `POST /autonomous`, in
`autonomous.rs`.

The program's own server is not here. Every container's program is its
own HTTP server, on the loopback at the port `port()` names, and the
proxy dials it, forwarding what the provider's server asks:
`/register` on either kind of container - `register` is its body,
the arguments, the template id and the image - and, for an agent container, the
loop's `/run` and `/enqueue` that `agent` states; for a tool
container, the MCP server at `/mcp` that `tool` states. Each surface
is stated there, once, and nothing here stands between the two. What
the arguments may be is asked of no program: it is the image's
`/.diverge/DIVERGE.md`, which the proxy reads from the container."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .client import *  # noqa: F403
from .civilization import *  # noqa: F403
from .error import *  # noqa: F403
from .inside_port import *  # noqa: F403
from .mcp import *  # noqa: F403
from .mcp_peer import *  # noqa: F403
from .port import *  # noqa: F403
from .postgres import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        agent as agent,
        register as register,
        tool as tool,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("agent", "register", "tool"))
