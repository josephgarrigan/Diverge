"""An error the civilization met keeping a tool, as the tool's log keeps it."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.shared import error as shared_error

__all__ = ["Error"]


class Error(Model):
    """An error of the civilization's own, met keeping the tool: kept under
    its own member so nothing in it is mistaken for the item's `type`.

    The same error kept again with nothing between is counted on this
    one, as an agent's log counts it: see the agent log's `Error`."""

    error: shared_error.Error
    """The error, whole."""
    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many times in a row the log kept it: `1` for once."""
    latest: UtcDateTime
    """When the log kept it last: an RFC 3339 timestamp in UTC, as
    `created` is."""
