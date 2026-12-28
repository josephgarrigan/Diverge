"""The client side of a generation request: what a client sends.

`request` is the whole of what goes on the wire: the `Generation` the
connection is in from now on. `execute` performs the exchange rather
than describing it: hand it a `Handle` and the request, and it says
whether the generation was taken."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request",))
