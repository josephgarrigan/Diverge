"""A resource read that failed, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.shared import error as shared_error

__all__ = ["ReadError"]


class ReadError(Model):
    """A `Read` the tool did not answer, or answered with an error, in
    the words the civilization has. An agent's read is asked of each served
    tool in turn until one answers; each tool asked keeps its own read,
    and each that did not hold the resource its own error."""

    read: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The read's `logs_index`."""
    error: shared_error.Error
    """The error, whole."""
