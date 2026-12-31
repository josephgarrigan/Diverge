"""The info response: the civilization's version, unauthorized, or a failure."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .info import *  # noqa: F403
from .frame import *  # noqa: F403

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ())
