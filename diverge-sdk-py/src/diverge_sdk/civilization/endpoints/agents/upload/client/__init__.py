"""The client side of an upload: what a client sends. `request` opens
the scope: the destination, and a directory's files. `channel_response`
is what the client answers each content channel the civilization opens with:
the file's bytes in pieces, then the finish. `channel_request` is the
one channel a client opens of its own: the upload's cancel. `execute`
performs the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        channel_response as channel_response,
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('channel_request', 'channel_response', 'request', ))
