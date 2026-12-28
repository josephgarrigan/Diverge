"""One request, as a list of the requests made of the caller holds it."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.civilization.endpoints.requests.id import RequestId
from diverge_sdk.shared.containers._content import ContentBlocks

__all__ = ["Request", "key"]


class Request(Model):
    """One pending request made of the caller."""

    id: RequestId
    """What the request is known by: what an answer to it names."""
    request: ContentBlocks
    """The request: its content, in order, as its creator wrote it. The
    civilization reads none of it."""
    respondable: bool
    """Whether the request takes an answer, as its creator said at its
    create. `False`: an answer is not taken, and the request stands until
    its creator takes it back."""
    from_: Creator = Field(alias="from")
    """Who made the request: an account, by its identity, or an agent or a
    tool, as the civilization names a party - see `Creator`. Whom an answer goes
    to."""
    created: UtcDateTime
    """When the request was made, an RFC 3339 timestamp in UTC."""


def key(request: Request) -> RequestId:
    """Keyed by the id: see `shared.listing.Keyed`."""
    return request.id
