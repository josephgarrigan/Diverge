"""The server side of a message: what the civilization sends (`response`).
The civilization answers once, when the message's fate is known, or, watched,
with what the agent's log takes of it; it opens no channels of its own,
and answers nothing on the client's cancel channel."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
