"""Watching a container's filesystem.

The caller opens a channel that carries nothing (the channel is the ask,
and there is no request type) and the provider answers with a
`shared.filetree` stream over the container's root: one snapshot, then
one frame per change, for as long as the channel lives. Every path is
relative to the container's root.

A channel rather than the main stream, so a caller that wants no tree
pays for none, and two callers on one container can each watch on their
own terms. Every channel is a fresh subscription, starting whole.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
