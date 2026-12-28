"""The client side of an identities list: what a client sends.

`request` is the whole of what goes on the wire. A client asks and
then listens; it has nothing to send back, so there is no `response`
here the way there is on the other side.

# And a way to use it

`execute` performs the exchange rather than describing it: hand it
a `Handle` and the request,
and get the civilization's answer."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('request', ))
