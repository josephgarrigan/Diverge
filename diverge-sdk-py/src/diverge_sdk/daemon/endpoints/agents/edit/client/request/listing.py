"""One tool an agent's record lists."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.daemon.reference.remote import Remote

__all__ = ["Listing", "LISTING", "Here", "remote"]


class Here(Strict):
    """A tool of this daemon, as a `Listing` says it: the empty object."""


Listing = Annotated[Remote | Here, Field(union_mode="left_to_right")]
"""One entry of an agent's `tools`: where the tool made from the
template the entry is keyed by runs. The empty object `{}` for a tool of
this daemon (`Here`); or where on another daemon it is, `{"daemon":...}`,
`{"daemon":...,"route":[...]}`, `{"daemon":...,"agent":{...}}`: a
`Remote`. Untagged JSON, told apart by its members: an object with any
member that is no `Remote`'s, or with a `route` or an `agent` and no
`daemon`, does not validate. The shapes are tried in this order, as
serde tries them.

Whose a tool of this daemon is, is not said here: its template's image
says: the agent's own where its `scope` is `instance`, and the one
every agent shares where it is `template`."""

LISTING: TypeAdapter[Remote | Here] = TypeAdapter(Listing)


def remote(listing: Remote | Here) -> Remote | None:
    """Where on another daemon the tool is; `None` for a tool of this
    daemon. The Rust's `Listing::remote`."""
    return listing if isinstance(listing, Remote) else None
