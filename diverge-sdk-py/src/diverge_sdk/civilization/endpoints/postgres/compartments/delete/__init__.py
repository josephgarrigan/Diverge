"""Deleting a compartment. One request, one answer. A client names a
compartment; the civilization answers that it is gone, with everything
in it, that there is none, that it is not one a delete removes
now, that a container holds it, unauthorized, or that it failed, and
the scope finishes. Which compartments a delete removes, and when,
is stated in `compartments`.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer is
in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
