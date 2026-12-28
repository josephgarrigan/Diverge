"""One image a publish takes platforms from."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.platform import Some

__all__ = ["Part"]


class Part(Model):
    """One image of a publish, by its digest, and the platforms taken of it."""

    digest: str
    """Which image, by its manifest digest, `<algorithm>:<hex>`."""
    platforms: Some | None = Field(default=None, exclude_if=is_none)
    """The platforms to take of it: one or more, each once, each a platform
    string such as `linux/amd64`. Absent, every platform its manifest
    names. A list that is empty does not parse."""
