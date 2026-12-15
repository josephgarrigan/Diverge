"""Running a tool container from an image.

Split by who SENDS: `client` is the caller's traffic, `server` the
provider's.

The scope a run opens is the container's LIFE. It carries the image
pull, the container's registration (its permissions held) and the
mounts' content on channels the provider opens, then the container's id
and its MCP server's name on channel `0`, and then the proxy's word there whenever the container
goes active and inactive, for as long as the container runs. Holding
the scope open is what keeps the container; the id is what names it to
anything outside, and it is minted in that stream and nowhere else.

Channels go both ways here. The provider opens them for what it needs
from the caller (an image the caller serves, content it does not hold)
and for everything the container asks of the caller: its database
connections and its daemon connection. The caller
opens them to reach into the container: its files, its tree, one more
mount made while it runs, its MCP server. Same scope, opposite
directions, and neither side's channel numbers mean anything to the
other."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
