"""The agent inside the harness."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.containers.request.image import Image

__all__ = ["Agent"]


class Agent(Model):
    """An agent of this civilization's, as the civilization attests it: the `agent`
    kind of a `Caller`, on the `_meta` of every request its container
    sends outward, and what every chunk it says is stamped with. Its
    image and its key (`civilization.key.Agent`), flat beside the kind:
    `"image":{...},"template":...,"index":...,"name":...`. An agent is
    always run from its image, so the image is always here.

    The key's members are repeated here, after the image, as serde
    flattens them."""

    image: Image
    """The image the agent was made from."""
    template: str
    """The agent's template, by id."""
    index: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The agent's number among all agents ever made from that
    template."""
    name: str | None = Field(default=None, exclude_if=is_none)
    """Its name, when it has one."""
