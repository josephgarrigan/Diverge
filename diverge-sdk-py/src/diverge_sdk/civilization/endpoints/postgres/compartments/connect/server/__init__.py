"""The server side of a connect: what the civilization sends.

`response` is the whole of it: what the database says, or the one
answer that says why there is no connection."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("response",))
