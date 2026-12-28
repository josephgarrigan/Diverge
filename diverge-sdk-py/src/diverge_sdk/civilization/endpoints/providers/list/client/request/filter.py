"""What narrows a list of providers."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.shared.identity import Identity

__all__ = ["Filter"]


class Filter(Model):
    """The filter over providers: every member optional, and every one given
    a condition a provider passes or does not. In a list request it is
    flattened into the request and narrows what the civilization sends. A filter
    with no member given passes every provider."""

    identities: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """Any one of these identities. Absent when empty, and then any."""
    connected: bool | None = Field(default=None, exclude_if=is_none)
    """Whether the civilization's `Status` with it is `connected`: `true`, or not —
    disconnected, or a different version — `false`; absent, either."""
    enabled: bool | None = Field(default=None, exclude_if=is_none)
    """Whether its record is enabled: `true`, `false`; absent, either."""
