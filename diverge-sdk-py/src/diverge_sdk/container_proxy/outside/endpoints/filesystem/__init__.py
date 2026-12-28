"""The container's filesystem, from the server's side: watched, read and written.

Three scopes, each the last hop of a channel the caller opens on the provider:
`tree` is the container's tree as a stream, `read` one file's bytes, and `write`
one file put in place. Their shapes are `shared.containers`'s and
`shared.filetree`'s where they exist there; what is this wire's own is what the
server names to open
each."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        read as read,
        tree as tree,
        write as write,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("read", "tree", "write"))
