"""The client side of a postgres list: what a client sends.

`request` opens the scope, and `channel_request` is the one channel a
client opens on it, the cancel: a list kept open has no end of its
own, so the client says when it is done. A client sends nothing else;
there is no `response` here the way there is on the other side.

# And a way to use it

`execute` performs the exchange rather than describing it: hand it a
`Handle` and the request, read the list off the stream it hands back,
and cancel it with the cancel it hands back beside."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("channel_request", "request",))
