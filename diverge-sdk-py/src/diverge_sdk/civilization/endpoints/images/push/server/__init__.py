"""The server side of an image push: what the civilization sends.

`response` is the push's progress and the one answer that ends it;
`channel_request` is what the civilization asks the client for on channels
it opens — the provider's own asks, carried as they came."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel_request as channel_request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("channel_request", "response",))
