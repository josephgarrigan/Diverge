"""Watching an agent's container's filesystem, whole.

A client names an agent; the civilization sends a snapshot of the
container's whole tree - and then one
frame per change, for as long as the scope lives, and finishes when
the client cancels or the agent is deleted; or answers that no agent
is the one named, unauthorized, or that it failed, and finishes. The
tree is the provider protocol's
`filetree` stream, passed on as it comes. An agent's container that is not running is started for the
watch - with every tool the agent is served, any one of which failing to deploy fails the start and the request with it -
and held up until the scope ends, when its idle time begins; one the civilization has running
anyway is used as it runs.

Split by who SENDS, as everywhere else. A client asks - so the
question and the cancel are in `client` - and the civilization answers,
so the answer is in `server`. Neither side holds both halves of
the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
