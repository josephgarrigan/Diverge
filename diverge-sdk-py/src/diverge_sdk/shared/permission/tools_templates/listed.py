"""The tool templates a grant lists."""

from __future__ import annotations

from diverge_sdk._model import Strict

__all__ = ["Listed"]


class Listed(Strict):
    """Exactly the tool templates listed, as a grant's `within` names
    them: the object `{"ids":[...]}`, one member and no other, so that it
    decodes as neither the word `"any"` nor a tags test. Each is a
    template by its id. It reaches those and no other, whatever their
    tags, judged at every request; one that does not exist, or no longer
    does, is reached by nothing. An empty list reaches nothing. See
    `shared.permission.Reach`."""

    ids: list[str]
    """The tool templates reached."""
