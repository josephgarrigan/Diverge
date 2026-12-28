"""A resource read the run went down under, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model

__all__ = ["ReadInterrupted"]


class ReadInterrupted(Model):
    """A `Read` still open when the tool's run went down: its answer,
    kept just before the run's `inactive` and `undeployed`. The caller
    was answered with an error saying the read was interrupted."""

    read: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The read's `logs_index`."""
