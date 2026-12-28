"""One tool an agent's record lists."""

from __future__ import annotations

from diverge_sdk._model import Strict

__all__ = ["Listing"]


class Listing(Strict):
    """One entry of an agent's `tools`: the empty object `{}`, for the
    tool made from the template the entry is keyed by. An object with any
    member does not validate.

    Whose the tool is, is not said here: its template's image says: the
    agent's own where its `scope` is `instance`, and the one every agent
    shares where it is `template`."""
