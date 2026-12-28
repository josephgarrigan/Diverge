"""The answers a provider sends on the channels a caller opened.

`filetree` is the container's tree, `read` a file's bytes, `write_path` whether
one landed, `transfer` whether one landed in another container, `postgres` what
the container wrote on a database connection, `civilization` what its program
sent on a civilization connection, `exec` a command's stream. `enqueue` is the
fate of what a caller sent the agent: the family's own, an alias of the shape
`shared.containers` defines. What the agent says is not here: it rides the
scope's own main stream,
`response`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        enqueue as enqueue,
        exec as exec,
        filetree as filetree,
        postgres as postgres,
        read as read,
        transfer as transfer,
        write_path as write_path,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        ("civilization", "enqueue", "exec", "filetree", "postgres", "read", "transfer", "write_path"),
    )
