"""The compartments a grant lists."""

from __future__ import annotations

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.postgres.compartments.compartment import Compartment

__all__ = ["Listed"]


class Listed(Strict):
    """Exactly the compartments listed, as a grant's `within` names them:
    the object `{"compartments":[...]}`, one member and no other, so
    that it decodes as neither the word `"any"` nor a tags test. Each is
    a `Compartment`, an agent in it by its template and index: one
    naming an agent by name reaches nothing. An empty list reaches
    nothing."""

    compartments: list[Compartment]
    """The compartments reached."""
