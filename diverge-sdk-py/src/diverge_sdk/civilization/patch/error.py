"""Why a patch could not be applied."""

from __future__ import annotations

from dataclasses import dataclass
from typing import Literal

__all__ = ["Error", "Kind", "KindName"]

KindName = Literal["pointer", "missing", "index", "container", "test", "descendant", "root"]
"""Which of `Kind`'s variants."""


@dataclass(frozen=True)
class Kind:
    """Why one operation failed, by `kind`:

    - `pointer`: the pointer is not one (no leading `/`, or an escape
      that is neither `~0` nor `~1`).
    - `missing`: nothing is at the path, and the operation needs
      something there.
    - `index`: a token names a place in a list that is not an index of
      it: not a number, past its end, or `-` where only an `add` may
      say it.
    - `container`: the path goes into something that is neither an
      object nor a list.
    - `test`: what is at the path is not the value tested for.
    - `descendant`: a `move` would put a value inside itself (`from`
      set).
    - `root`: the whole document cannot be removed or moved (no
      `path`)."""

    kind: KindName
    """Which."""
    path: str | None = None
    """The pointer, for every kind but `root`; where to, for
    `descendant`."""
    from_: str | None = None
    """Where from, for `descendant`."""

    def __str__(self) -> str:
        if self.kind == "pointer":
            return f"`{self.path}` is not a JSON pointer"
        if self.kind == "missing":
            return f"nothing is at `{self.path}`"
        if self.kind == "container":
            return f"`{self.path}` goes into something that is neither an object nor a list"
        if self.kind == "index":
            return f"`{self.path}` names no index of the list"
        if self.kind == "test":
            return f"what is at `{self.path}` is not the value tested for"
        if self.kind == "descendant":
            return f"`{self.from_}` cannot be moved into `{self.path}`, which is inside it"
        return "the whole document cannot be removed or moved"


class Error(Exception):
    """The operation that failed, by its place in the patch, and why.
    Nothing was applied."""

    index: int
    """Which operation, counted from `0`."""
    operation: str
    """Its name, as `op` spells it."""
    kind: Kind
    """Why."""

    def __init__(self, index: int, operation: str, kind: Kind) -> None:
        super().__init__(f"#{index} {operation}: {kind}")
        self.index = index
        self.operation = operation
        self.kind = kind
