"""The server side of an agents connect: what the civilization sends.
`response` is the one answer on the scope's main stream;
`channel_response` is what answers each channel the client opens. The
civilization opens no channel of its own on a connect."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        channel_response as channel_response,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('channel_response', 'response', ))
