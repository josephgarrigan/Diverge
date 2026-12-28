"""What narrows a list of images."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.civilization.agent_log.identity import Identity

__all__ = ["Filter"]


class Filter(Model):
    """The filter over the images in the civilization's Stores: every member
    optional, and every one given a condition an image passes or does not.
    In a list request it is flattened into the request and narrows what
    the civilization sends. It is not what an images grant reaches by: a grant
    reaches providers, see `grant.images`. A filter with no member given
    passes every image.

    # Any one of

    A member that lists candidates matches an image that is any one of
    them, or is held by any one of them. An empty list is absent, and
    matches every image."""

    providers: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """In the civilization's Store on any one of these providers: see `Identity`."""
    digests: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these digests, `<algorithm>:<hex>`, on whichever provider."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The earliest `created` to list, inclusive; absent, no earliest."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """The latest `created` to list, inclusive; absent, no latest."""
