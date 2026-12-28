"""A tool call the run went down under, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model

__all__ = ["CallInterrupted"]


class CallInterrupted(Model):
    """A `Call` still open when the tool's run went down: its answer,
    kept by the civilization just before the run's `inactive` and
    `undeployed`, whose `reason` says why. The caller was answered with
    an error saying the call was interrupted."""

    call: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The call's `logs_index`."""
