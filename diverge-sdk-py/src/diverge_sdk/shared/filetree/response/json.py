"""The tree and its frames as JSON, tagged.

On the wire a filetree is postcard, which knows a variant by its index
and nothing else. For a client that prints what it reads (the civilization's
filetree answers) the same data is written tagged: every object
carries `type`, snake case, beside its members. Here the models `Frame`
and `Node` already state that form, so the JSON shapes are those, and
the serializers hand back the values as they are.
"""

from __future__ import annotations

from .frame import Frame, Inserted, Modified, Removed, Snapshot
from .node import Directory, File, Node, Symlink

__all__ = ["FrameJson", "NodeJson", "frame", "nodes"]

FrameJson = Frame
"""A frame as JSON: `type` is `snapshot`, `inserted`, `modified` or
`removed`, the members the frame's own, nodes as `NodeJson`."""

NodeJson = Node
"""A node as JSON: `type` is `file`, `directory` or `symlink`, the
members the node's own, a directory's children as these."""


def frame(value: Snapshot | Inserted | Modified | Removed) -> Snapshot | Inserted | Modified | Removed:
    """A frame as JSON writes it."""
    return value


def nodes(value: list[File | Directory | Symlink]) -> list[File | Directory | Symlink]:
    """Nodes as JSON writes them."""
    return value
