"""What a filetree response frame carries."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.wire.decode import DecodeError, value
from diverge_sdk.wire.postcard import PostcardError, Reader, Writer

from .node import Node, read_node, write_node

__all__ = ["Frame", "FRAME", "Snapshot", "Inserted", "Modified", "Removed", "encode", "decode"]


class Snapshot(Strict):
    """The whole tree: the root's entries, recursively.

    The first frame of every stream, and the only frame that may come
    again: a source that lost track of the tree (a watch whose event
    queue overflowed) sends a fresh one rather than deltas it cannot
    know. Each replaces the tree whole."""

    type: Literal["snapshot"] = "snapshot"
    children: list[Node]
    """The root's entries. The root itself is not among them and is not
    described: see `Root`."""


class Inserted(Strict):
    """A node came into existence at a path that held nothing. Also how
    a node arrives by rename, from elsewhere in the tree or from outside
    it."""

    type: Literal["inserted"] = "inserted"
    path: list[str]
    """Where the node appeared. The last element equals `node`'s
    `name`. Components rather than a joined string: a path is a
    sequence, and joining it would invent a separator."""
    node: Node
    """The node's complete value. A directory carries its whole
    subtree."""


class Modified(Strict):
    """A node that already existed changed, staying where it was."""

    type: Literal["modified"] = "modified"
    path: list[str]
    """The node's path, unchanged by this frame."""
    node: Node
    """The node's complete new value, replacing the old one. A directory
    carries its whole subtree, so this replaces rather than merges."""


class Removed(Strict):
    """A node ceased to exist. A directory takes its whole subtree with
    it: no per-descendant removals follow. Also how a node leaves by
    rename."""

    type: Literal["removed"] = "removed"
    path: list[str]
    """The vanished node's path."""


Frame = Annotated[Snapshot | Inserted | Modified | Removed, Field(discriminator="type")]
"""One change on a filetree stream, in its JSON form: tagged by `type`.

`Snapshot` establishes the tree. Every other variant names exactly one
node by its path (components relative to the root) and says what
became of it: it appeared, changed in place, or ceased to exist.
Insertion and modification are distinguished as INFORMATION, not a
constraint: a consumer may treat the two identically, which is what
keeps the fold tolerant of replay. A delta that carries a node carries
its COMPLETE value, never a patch. There is no move: a rename is
`Removed` at the path it left and `Inserted` at the path it arrived at.

On the wire a frame is postcard: the variant's INDEX (snapshot 0,
inserted 1, modified 2, removed 3) then its members, no names, every
length a varint. Variant ORDER is part of the wire format: new
variants go on the END."""

FRAME: TypeAdapter[Snapshot | Inserted | Modified | Removed] = TypeAdapter(Frame)

SNAPSHOT = 0
INSERTED = 1
MODIFIED = 2
REMOVED = 3


def _string(writer: Writer, value: str) -> None:
    writer.string(value)


def encode(frame: Snapshot | Inserted | Modified | Removed) -> bytes:
    """The frame's postcard bytes."""
    writer = Writer()
    if isinstance(frame, Snapshot):
        writer.varint(SNAPSHOT).seq(frame.children, write_node)
    elif isinstance(frame, Inserted):
        writer.varint(INSERTED).seq(frame.path, _string)
        write_node(writer, frame.node)
    elif isinstance(frame, Modified):
        writer.varint(MODIFIED).seq(frame.path, _string)
        write_node(writer, frame.node)
    else:
        writer.varint(REMOVED).seq(frame.path, _string)
    return writer.finish()


def decode(data: bytes) -> Snapshot | Inserted | Modified | Removed:
    """A frame out of its postcard bytes, the whole payload consumed. Bytes
    that are not one are the `body` `DecodeError`."""
    reader = Reader(value(data))
    try:
        index = reader.varint()
        frame: Snapshot | Inserted | Modified | Removed
        if index == SNAPSHOT:
            frame = Snapshot(children=reader.seq(read_node))
        elif index == INSERTED:
            frame = Inserted(path=reader.seq(Reader.string), node=read_node(reader))
        elif index == MODIFIED:
            frame = Modified(path=reader.seq(Reader.string), node=read_node(reader))
        elif index == REMOVED:
            frame = Removed(path=reader.seq(Reader.string))
        else:
            raise PostcardError("varint")
        reader.end()
    except PostcardError as cause:
        raise DecodeError("body") from cause
    return frame


