"""The client side of a civilizations delete: what a client sends.

`request` is the whole of what goes on the wire; `execute` performs
the exchange and hands back the civilization's answer."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .execute import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request",))
