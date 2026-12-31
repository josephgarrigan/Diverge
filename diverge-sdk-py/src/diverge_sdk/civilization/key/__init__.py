"""What an agent or a tool is, once and for all: how one list item
points at another.

A name is optional and may be given again once its holder is deleted,
so nothing that has to keep pointing at an agent points by name. An
`Agent` is its template and its index, with its name beside, when it
has one, for a reader. A `Tool` is its template and its `Owner` (the
agent, or nobody in particular) and has no name. The
agents list names an agent's tools this way and the tools list a tool's
agents, and a `creator` names a maker the same way."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .agent import *  # noqa: F403
from .owner import *  # noqa: F403
from .tool import *  # noqa: F403

if TYPE_CHECKING:
    from . import exact as exact

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("exact",))
