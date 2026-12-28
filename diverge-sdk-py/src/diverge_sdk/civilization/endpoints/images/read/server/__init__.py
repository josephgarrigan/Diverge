"""The server side of the civilization's read scope: what the civilization sends.

`response` is the one frame it sends on the main stream, first: the
answer to whether it can supply the image. After a held, nothing more
comes on channel `0` until the finish; after anything else, the finish
follows at once. `channel_response` is the three answers, one module
per kind of channel the caller opens, each the provider scope's own."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel_response as channel_response,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("channel_response", "response",))
