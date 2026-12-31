"""The logs of accounts: see `command_log`.

`delete` is the one request: the oldest entries of them, or all."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        delete as delete,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("delete",))
