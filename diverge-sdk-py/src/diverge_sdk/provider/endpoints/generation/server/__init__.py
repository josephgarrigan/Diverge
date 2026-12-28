"""The server side of a generation request: what a provider sends.

`response` is the whole of it. A provider answers whether the generation
stated is taken, and is done; it opens no
channel."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("response",))
