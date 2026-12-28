"""The request, made."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.civilization.endpoints.requests.id import RequestId

__all__ = ["Created"]


class Created(Model):
    """The request exists: the parties it is made of list it."""

    id: RequestId
    """What it is known by, drawn at random by the civilization: what each party
    lists it under, and answers it by."""
