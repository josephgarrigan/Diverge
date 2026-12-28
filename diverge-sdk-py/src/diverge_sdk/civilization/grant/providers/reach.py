"""Which providers a grant reaches."""

from __future__ import annotations

from collections.abc import Sequence

from pydantic import Field

from diverge_sdk._model import Strict, is_empty
from diverge_sdk.shared.identity import Identity
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Reach"]


class Reach(Strict):
    """Which of the civilization's providers a grant reaches: by identity, by
    the tags on their records, or by both. Read as a TEST, as every
    `within` is: a provider passes when it passes every member given.
    The rules:

    1. **`identities`**: the provider is any one of these. Absent when
       empty, and then any provider.
    2. **`all_tags`**: the provider's record carries every one of these.
       Absent when empty, and then any tags.
    3. **`any_tags`**: the provider's record carries any one of these.
       Absent when empty, and then any tags.
    4. **Identities and tags are never together** in a `within`: such a
       `within` does not validate (see `shared.permission.Only`). Either
       is two grants. As a value built in code, both given, all hold.
    5. **No other member validates**: a grant must never widen by being
       misread.

    It is the `within` of every grant that acts over a provider or
    through one: `providers`, over the records, and `images`, over the
    civilization's Stores on them."""

    identities: list[Identity] = Field(default_factory=list[Identity], exclude_if=is_empty)
    """Any one of these providers. Absent when empty, and then any
    provider."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the provider's record's tags. Absent when
    empty, and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the provider's record's tags; with
    `all_tags`, both hold. Absent when empty, and then any tags."""

    def reaches(self, identity: Identity, tags: Sequence[str]) -> bool:
        """Whether the reach passes the provider `identity`, whose record
        carries `tags`: rules 1 to 4."""
        return (
            (not self.identities or identity in self.identities)
            and all(tag in tags for tag in self.all_tags)
            and (not self.any_tags or any(tag in tags for tag in self.any_tags))
        )

    def mixed(self) -> str | None:
        """As a grant's `within`: `identities` names records, and
        `all_tags` and `any_tags` are the tags. See
        `shared.permission.Only`."""
        return mixed([bool(self.identities)], bool(self.all_tags) or bool(self.any_tags))
