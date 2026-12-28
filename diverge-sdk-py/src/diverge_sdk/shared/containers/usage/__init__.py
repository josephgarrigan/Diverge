"""How much of something a running container is using: its memory,
or its own disk.

A client opens a channel on a run's scope: one for the memory,
another for the disk: whose request is its tag and nothing more,
and the provider answers on that same channel with one
`response::Frame`: the count, in bytes, as the provider measures
it at that instant, or why there is none. Each of the two is a
capability a provider holds out or does not: see
`ContainersCapabilities`.

# Whose measure

The provider's. It runs the container, and how it counts is its
own: nothing here asks the container, and nothing here says how
the count is taken.

- **Memory** is the memory the container holds. A provider may
  leave out of it what the kernel would give up the moment it was
  wanted: file cache: and one that does counts less than the
  container's own accounting shows.
- **Disk** is what the container has written to its own writable layer: not its
  image.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
