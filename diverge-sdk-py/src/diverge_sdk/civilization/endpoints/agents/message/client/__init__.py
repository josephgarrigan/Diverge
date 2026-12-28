"""The client side of a message: what a client sends (`request`), the
one channel it may open on the scope, the cancel of a watch
(`channel_request`), and `execute` and `watch`, which perform the
exchange."""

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
