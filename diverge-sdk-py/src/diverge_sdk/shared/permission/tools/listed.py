"""The tools a grant lists."""

from __future__ import annotations

from diverge_sdk._model import Strict

from .key import Key

__all__ = ["Listed"]


class Listed(Strict):
    """Exactly the tools listed, as a grant's `within` names them: the
    object `{"tools":[...]}`, one member and no other, so that it decodes
    as neither the word `"any"` nor a tags test. Each is a `Key`: the
    tool's template and whose the tool is. It reaches those and no other,
    whatever their tags, judged at every request; one that does not
    exist, or no longer does, is reached by nothing. An empty list
    reaches nothing. See `shared.permission.Reach`."""

    tools: list[Key]
    """The tools reached."""
