"""The client side of an image push: what a client sends.

`request` opens the scope; `channel_response` is what the client
answers on the channels the civilization opens — a manifest, a blob, a
proof. The one channel a client opens of its own on a push is its
cancel, in `channel_request`.

# And a way to use it

`execute` performs the exchange rather than describing it: hand it a
`Handle`, a `request.Frame` and the caller's `OciStore`, and read the
push's progress and its result off the stream it hands back, while the
civilization's asks are answered from the store."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        channel_response as channel_response,
        channel_request as channel_request,
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("channel_response", "channel_request", "request",))
