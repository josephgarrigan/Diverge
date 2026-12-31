"""The client side of a tool container begin: what the server sends.

`request` opens the scope. `channel_request` reaches into the container
once it has begun. `channel_response` answers the channels the proxy
opens.

# And a way to use it

`execute` performs the exchange rather than describing it: hand it the
`Handle` to the proxy and the tool, and get back the scope's handle, the
asks the proxy opens, the container's activity and the name its MCP
server gives itself."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        channel_response as channel_response,
        execute as execute,
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("channel_request", "channel_response", "execute", "request"))
