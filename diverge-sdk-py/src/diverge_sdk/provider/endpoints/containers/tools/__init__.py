"""An MCP server in a container.

The image runs an MCP server, made of the `arguments` on the request
that made the container (`shared.containers.request.Container`), and the
caller speaks to it over the five exchanges `shared.mcp` defines, each
on a channel of its own. Nothing else distinguishes it from an agent
container: the same request makes it, the same `shared.containers.info`
says what its arguments may be, the same channels read and write its
files and watch its tree, and it asks the same things of the caller: a
database, its civilization connection, tools of its own.

`run` owns the container."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        run as run,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("run",))
