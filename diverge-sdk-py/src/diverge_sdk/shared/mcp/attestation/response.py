"""An answer's `_meta`, as an agent container reads it."""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

from .request import read
from .tool import TOOL, Tool

__all__ = ["response"]


def response(meta: Mapping[str, Any]) -> Tool:
    """The `_meta` of an answer an agent container received, read as the
    `Tool` the daemon attested: who answered, with its image, its
    template and whose it is.

    For agents in agent containers alone: it is the `_meta` of the four
    results, of each tool of a tools list, of each resource of a
    resources list, and of each notification that carry this, and
    nothing a tool container receives does. A `_meta` without `KEY` is
    `Error` `missing`; one whose value is not a tool (the agent's kind,
    or not the type) is `invalid`. Another daemon's tool is no error: it
    carries the image and the template the daemon that runs it told, as
    `Tool` states."""
    return read(meta, TOOL)
