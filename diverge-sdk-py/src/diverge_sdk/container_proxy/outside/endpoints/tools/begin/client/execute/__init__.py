"""Performing a begin on a tool container, rather than describing it.

`execute` opens the scope, waits for `Begun`, and hands back four
things: an `ExecuteHandle`, through which the server opens the family's
own channels and answers the proxy's; the `outside.client.Asks` the
proxy opens on the scope, to relay; the `Events`, the container's
activity off the main stream; and what the program is, a
`Registered`.

Its own files are flattened into it, so everything is named through
this module and not through the file it lives in."""

from .error import *  # noqa: F403
from .events import *  # noqa: F403
from .execute import *  # noqa: F403
from .execute_handle import *  # noqa: F403
