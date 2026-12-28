"""The server side of a frontend request: what the civilization sends.
`response` is the whole of it: the answer, or the one frame that says
why there is none."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
