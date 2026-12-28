"""The server side of an identities login: what the civilization sends.

`response` is the whole of it: the code to approve, then the
outcome; or a refusal. The civilization opens no channel of its own on a
login; the one channel on it is the client's cancel."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
