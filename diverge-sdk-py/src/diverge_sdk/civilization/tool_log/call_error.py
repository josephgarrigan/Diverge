"""A tool call that failed, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.shared import error as shared_error

__all__ = ["CallError"]


class CallError(Model):
    """A `Call` the tool did not answer: it could not be started, or the
    exchange failed, in the words the civilization has."""

    call: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The call's `logs_index`."""
    error: shared_error.Error
    """The error, whole."""
