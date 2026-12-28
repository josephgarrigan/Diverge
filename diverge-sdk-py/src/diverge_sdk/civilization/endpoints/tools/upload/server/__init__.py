"""The server side of an upload: what the civilization sends. `channel_request`
is the content ask, the one channel it opens, once per file; `response`
is its one answer."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('channel_request', 'response', ))
