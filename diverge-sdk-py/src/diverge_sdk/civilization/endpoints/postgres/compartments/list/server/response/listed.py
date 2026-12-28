"""One compartment, as a list reports it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.endpoints.postgres.compartments.compartment import Compartment, Kind

__all__ = ["Listed", "key"]


class Listed(Model):
    """One compartment as a list and a get report it: which it is, what kind
    of container it is of, its tags, since when it is on record, whether a
    delete would be allowed now, and how many connections containers hold
    through it now."""

    compartment: Compartment
    """Which compartment, an agent in it by its template and index: see
    `Compartment`."""
    kind: Kind
    """What kind of container it is of: see `Kind`. An `image` compartment's
    is the `type` of the image's document."""
    tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Its tags, sorted bytewise: what `tag` put on it and `untag` has not
    taken off. Absent when empty."""
    created: UtcDateTime
    """Since when it is on record: when the first connection that named
    it, or a create, made it. On the wire an RFC 3339 timestamp in UTC."""
    deletable: bool
    """Whether a `delete` would be allowed now, connections apart: see
    `compartments` for the rules."""
    connections: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many connections containers hold through it now. While it is not
    `0` a delete answers `InUse`."""


def key(listed: Listed) -> Compartment:
    """Keyed by the compartment itself: see `shared.listing.Keyed`."""
    return listed.compartment
