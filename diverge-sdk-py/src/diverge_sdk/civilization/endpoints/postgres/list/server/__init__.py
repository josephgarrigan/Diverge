"""The server side of a postgres list: what the civilization sends.

`response` is the whole of it: a connection added, changed or removed,
the word that the list is whole, unauthorized, or the error. The
civilization opens no channel of its own on a list; the one channel on
it is the client's cancel."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("response",))
