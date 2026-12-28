"""What the server sends back on a begin, one module per kind of channel
the proxy opens.

Every one answers the CONTAINER, relayed: `postgres` is what its
database said, `civilization` the server frames that answer a frame of its
civilization connection; each the shape `shared` defines."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        postgres as postgres,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("civilization", "postgres"))
