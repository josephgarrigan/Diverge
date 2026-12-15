"""The tool on the other side."""

from __future__ import annotations

from typing import Literal

from pydantic import TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.daemon.key.owner import Owner
from diverge_sdk.shared.containers.request.image import Image

__all__ = ["Tool", "TOOL", "image"]


class Tool(Model):
    """A tool, as the daemon attests it on the `_meta` of everything its
    server answers: the result of each of the four exchanges, each tool
    of a tools list, each resource of a resources list, each
    notification. One object, its `kind` the string `tool`:
    `{"kind":"tool","image":...,"template":...,"owner":...}`.

    A tool is its template and its owner, and the image its container
    was made from. The rules:

    1. **A tool this daemon runs**: the image and the template are the
       run request's, and the owner the agent the tool is for, or nobody
       in particular: see `daemon.key.Owner`.
    2. **A tool another daemon runs**, which an agent here lists: the
       owner is that daemon, as the agent's record names it, and the
       image and the template are what that daemon told in the
       `Connected` answer that opened the `tools.connect`, once, as the
       scope opened: this daemon's stamp, not that daemon's, which is
       replaced."""

    kind: Literal["tool"] = "tool"
    image: Image
    """The image it was made from."""
    template: str
    """The tool template it was made from, by id."""
    owner: Owner
    """Whose it is: see `daemon.key.Owner`."""


TOOL: TypeAdapter[Tool] = TypeAdapter(Tool)


def image(tool: Tool) -> Image:
    """The image the tool's container was made from."""
    return tool.image
