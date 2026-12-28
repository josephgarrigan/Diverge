"""Which record of its template a container is."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.civilization.key.owner import Owner

__all__ = ["Which", "WHICH", "Index", "OwnerVariant"]


class Index(Strict):
    """An agent's: its number among all the agents the caller ever made
    from the template, as its list item carries it."""

    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class OwnerVariant(Strict):
    """A tool's, always: whose it is: the one agent it is for, or nobody
    in particular. See `Owner`."""

    owner: Owner


Which = Index | OwnerVariant
"""Which of the records made from its template a container is: the
caller's word, beside the template's id, for which one this is (an
agent's index, a tool's owner).
Externally tagged, snake case, and laid flat beside `template` wherever
it is carried: `"index":3`, or `"owner":"template"`, or
`"owner":{"agent":{"template":...,"index":...}}`."""

WHICH: TypeAdapter[Index | OwnerVariant] = TypeAdapter(Which)
