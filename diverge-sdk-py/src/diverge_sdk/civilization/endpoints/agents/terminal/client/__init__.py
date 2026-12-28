"""The client side of a terminal: what a client sends. `request` opens
the scope, and `channel_request` is every channel a client may open on
it: the close, stdin, a resize. `execute` performs the exchange: the
output, and the `Terminal` that writes."""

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
