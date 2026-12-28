"""The client side of the civilization's read scope: what a client sends.

`request` opens the scope, naming the one image it asks about and the
civilizations not to ask; `channel_request` is what the client opens on it:
the three OCI asks, and the cancel that ends the scope.

# And a way to use it

`execute` performs the exchange rather than describing it: hand it a
`Handle` and a `request.Frame`, get the answer — an `ExecuteHandle`
with one method per ask, and the cancel, where the image is held."""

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
