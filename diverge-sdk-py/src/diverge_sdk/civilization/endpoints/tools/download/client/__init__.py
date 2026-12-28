"""The client side of a download: what a client sends (`request`), the
one channel it opens on the scope, its cancel (`channel_request`), and
`execute`, which performs the exchange."""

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
