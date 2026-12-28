"""The client side of an agents connect: what a client sends. `request`
opens the scope, and `channel_request` is every channel a client may
open on it: the disconnect, and the five MCP exchanges. `execute`
performs the exchange and hands back a handle on the connected agent."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('channel_request', 'request', ))
