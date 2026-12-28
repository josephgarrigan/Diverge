"""How a Diverge program spawns another, so that nobody sees a window.

The civilization, the provider and the Postgres supervisor are services:
started detached from any console, running until they are stopped,
showing nothing. Every program one of them runs is a console program,
and on Windows a console program spawned by a process with no console
is given a fresh one of its own: a window, flashed at whoever is logged
in, for every invocation. `no_window` is the one rule that stops it,
applied at every spawn site, so that a reader auditing for the flash
looks for one name.

On Linux and macOS a process has no window to be given, and the rule
does nothing. It is gated inside, not at its call sites: a spawn site
is written once, the same on every host.
"""

from __future__ import annotations

import sys
from collections.abc import MutableMapping
from typing import Any, TypeVar

__all__ = ["no_window"]

_Options = TypeVar("_Options", bound=MutableMapping[str, Any])


def no_window(options: _Options) -> _Options:
    """`options` -- the keyword arguments of `subprocess.Popen`,
    `subprocess.run`, `asyncio.create_subprocess_exec` or any of their
    kin -- set to spawn the child with no console window of its own,
    and answered back. On Windows this adds the `CREATE_NO_WINDOW`
    process creation flag, `0x08000000`, to `creationflags`, which is
    the only way a console-subsystem child of a windowless parent is
    kept from opening a console; it does not detach the child from the
    parent, and does not change its standard streams, which stay as the
    options set them. Elsewhere it does nothing.

        process = await asyncio.create_subprocess_exec(*argv, **no_window({"stdout": PIPE}))
    """
    if sys.platform == "win32":
        import subprocess

        options["creationflags"] = int(options.get("creationflags", 0) or 0) | subprocess.CREATE_NO_WINDOW
    return options
