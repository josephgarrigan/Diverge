"""One remote civilization, as this civilization records it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.shared.identity import Identity

from .id import CivilizationId

__all__ = ["Civilization", "key"]


class Civilization(Model):
    """One remote civilization this civilization reaches: a record of one account of ours
    there. The rules:

    1. **The ID** is how a relay names it: the hash of `civilization` and
       `identity` — see `CivilizationId.of` — so neither ever changes. The
       description, the address and the tags do.
    2. **The remote** is `civilization`, the identity the remote civilization answers
       a handshake as. Several records may name the same remote: each is
       another account of ours there.
    3. **Ours** is `identity`, the identity this civilization presents to it,
       one of the host's, from whatever issuer: it need not be the
       remote's.
    4. **Reached** by dialling `address`, over a pool of connections the
       civilization keeps to it: see the rules of `civilizations`."""

    id: CivilizationId
    """The ID: what it reaches and as whom, hashed. Unique among the records."""
    description: str
    """What it is, in the caller's words; empty where none was given."""
    civilization: Identity
    """The remote civilization, by the identity it answers as."""
    identity: Identity
    """The identity this civilization presents to it: our account there."""
    address: str
    """Where it is dialled: `host:port`, or a URL with a scheme of its
    own, as the caller wrote it. Empty where none was given: the remote
    is not reached until one is."""
    tags: list[str]
    """The tags on it, sorted."""
    created: UtcDateTime
    """When it was added."""
    creator: Creator
    """Who added it."""
    connections: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many connections this civilization has open to it now: those it
    keeps, whether or not anything uses them, and `0` while the remote
    is not reached or the record has no address."""


def key(civilization: Civilization) -> CivilizationId:
    """Keyed by the ID: see `shared.listing.Keyed`."""
    return civilization.id
