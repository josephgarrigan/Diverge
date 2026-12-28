"""An error a run answered with, as the log keeps it."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.shared import error as shared_error

__all__ = ["Error", "ErrorType"]

ErrorType = Literal["error"]
"""`Error`'s discriminator: always `error`."""


class Error(Model):
    """One error the log kept: `type` is the string `error`, and the
    error itself (the run that would not start, or the message the agent
    refused, in the words the civilization received) is whole under `error`.
    Kept under its own member rather than flattened so that nothing in
    it can be mistaken for the item's own `type`.

    Repeats:

    1. One entry for a run of the same error. An error the same as the
       log's latest item (an error too, its `error` equal member for
       member) is kept by counting it on that item, not as an item of
       its own: its `count` goes up by one, and its `latest` is when this
       one was kept.
    2. Anything between ends the run. An error after any other item is
       an item of its own, its `count` `1`.
    3. The entry's `created` is the first's, and is what a read's
       `created_from` and `created_to` span; `latest` is when the last
       of them was kept, `created` itself while `count` is `1`.
    4. A watch sends it again. A read that watches, and has sent the
       item, sends it again, whole, under the same `logs_index`, each
       time it is counted."""

    type: ErrorType = "error"
    """Always `error`."""
    error: shared_error.Error
    """The error, whole."""
    count: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """How many times in a row the log kept it: `1` for once."""
    latest: UtcDateTime
    """When the log kept it last: an RFC 3339 timestamp in UTC, as
    `created` is."""
