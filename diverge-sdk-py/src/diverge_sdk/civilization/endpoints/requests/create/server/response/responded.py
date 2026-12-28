"""The request's answer."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.civilization.creator.creator import Creator
from diverge_sdk.shared.containers._content import ContentBlocks

__all__ = ["Responded"]


class Responded(Model):
    """The one answer the request got."""

    response: ContentBlocks
    """The answer: its content, in order, as the party that answered wrote
    it. The civilization reads none of it."""
    from_: Creator = Field(alias="from")
    """Who answered: an account, by its identity, or an agent or a tool, as
    the civilization names a party — see `Creator`. One of those the request was
    made of."""
