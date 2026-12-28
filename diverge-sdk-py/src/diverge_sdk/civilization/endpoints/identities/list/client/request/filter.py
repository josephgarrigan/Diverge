"""What narrows a list of identities."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over the civilization's identities: every member optional, and
    every one given a condition an identity passes or does not. In a list
    request it is flattened into the request and narrows what the civilization
    sends; in a grant it is how far the grant reaches. A filter with no
    member given passes every identity.

    # Any one of, every one of

    A member that lists candidates matches an identity that is any one
    of them. An empty list is absent, and matches every identity."""

    identities: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """Exactly these identities, each by its issuer and its subject
    together. Absent when empty, and then any identity."""
    issuers: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """At any one of these issuers."""
    subjects: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these subjects, at whichever issuer."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the identity's tags, as `tag` put them.
    Absent when empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """At least one of these among the identity's tags. Absent when
    empty, and then any tags."""

    def mixed(self) -> str | None:
        """As a grant's `within`: `identities` and `subjects` name
        records, and `all_tags` and `any_tags` are the tags. Every other
        member narrows. See `shared.permission.Only`."""
        return mixed([bool(self.identities), bool(self.subjects)], bool(self.all_tags) or bool(self.any_tags))
