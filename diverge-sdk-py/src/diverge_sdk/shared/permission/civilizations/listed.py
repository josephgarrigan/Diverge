"""The remote civilizations a grant lists."""

from __future__ import annotations

from diverge_sdk._model import Strict
from diverge_sdk.civilization.endpoints.civilizations.id import CivilizationId

__all__ = ["Listed"]


class Listed(Strict):
    """Exactly the remote civilizations listed, as a grant's `within` names them:
    the object `{"ids":[...]}`, one member and no other, so that it
    decodes as neither the word `"any"` nor a tags test. Each is a
    remote civilization by the ID of the civilization's record of it. It reaches
    those and no other, whatever their tags; one that does not exist, or
    no longer does, is reached by nothing. An empty list reaches
    nothing."""

    ids: list[CivilizationId]
    """The remote civilizations reached."""
