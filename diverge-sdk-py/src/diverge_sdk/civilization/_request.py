"""The members every request of the civilization's wire begins with."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_none
from diverge_sdk.shared.relay import Relay

__all__ = ["RequestHead"]


class RequestHead(Model):
    """The two members every request carries, for a frame that inherits its
    others: named last among the bases, it is written first, as the
    Rust writes it. A frame that inherits none states them itself."""

    justification: str | None = Field(default=None, exclude_if=is_none)
    """The justification for running this command: why it is being run, in
    the caller's words. Mostly for the caller's authorizer to read: see
    `civilization.authorizer`. Absent, none given."""
    relay: Relay | None = Field(default=None, exclude_if=is_none)
    """Served by another civilization: see `Relay`. Absent, served here."""
