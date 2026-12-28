"""What narrows a list of compartments."""

from __future__ import annotations


from pydantic import Field

from diverge_sdk._model import Model, is_empty, is_none
from diverge_sdk.civilization._time import UtcDateTime
from diverge_sdk.container_proxy.inside.postgres import Scope
from diverge_sdk.civilization.endpoints.postgres.compartments.compartment import Compartment, Kind
from diverge_sdk.shared.permission.within import mixed

__all__ = ["Filter"]


class Filter(Model):
    """The filter over compartments: every member optional, and every one
    given a condition a compartment passes or does not. In a list request
    it is flattened into the request and narrows what the civilization sends; in
    a grant's `within` it is how far the grant reaches. A filter with no
    member given passes every compartment.

    # Any one of, every one of

    A member that lists candidates matches a compartment that is any one
    of them; `all_tags` one that carries every one of them, `any_tags` one
    that carries any one of them. An empty list is absent, and matches
    every compartment."""

    compartments: list[Compartment] = Field(default_factory=list[Compartment], exclude_if=is_empty)
    """Exactly these, each as the civilization answers it: an agent by its template
    and index, never by name. Absent when empty, and then any compartment."""
    scopes: list[Scope] = Field(default_factory=list[Scope], exclude_if=is_empty)
    """Any one of these of a container's three: `"instance"`, `"template"`,
    `"image"`. Absent when empty, and then any."""
    kinds: list[Kind] = Field(default_factory=list[Kind], exclude_if=is_empty)
    """Of any one of these kinds of container: see `Kind`. Absent when empty,
    and then any kind."""
    templates: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Of any one of these templates, by id: a `template` compartment's own,
    an agent's `instance`'s agent template, a tool's `instance`'s tool
    template. Absent when empty, and then any."""
    images: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Of any one of these images, by digest: an `image` compartment's own.
    Absent when empty, and then any."""
    deletable: bool | None = Field(default=None, exclude_if=is_none)
    """Whether a `delete` would be allowed now, connections apart — `true` —
    or not, `false`; absent, either."""
    all_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Every one of these among the compartment's tags. Absent when empty,
    and then any tags."""
    any_tags: list[str] = Field(default_factory=list[str], exclude_if=is_empty)
    """Any one of these among the compartment's tags; with `all_tags`, both
    hold. Absent when empty, and then any tags."""
    created_from: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """On record at or after this instant. On the wire an RFC 3339 timestamp.
    Absent, no lower bound."""
    created_to: UtcDateTime | None = Field(default=None, exclude_if=is_none)
    """On record at or before this instant. Absent, no upper bound."""

    def mixed(self) -> str | None:
        """As a grant's `within`, the one record-naming member is
        `compartments`: see `shared.permission.Only`."""
        return mixed([bool(self.compartments)], bool(self.all_tags) or bool(self.any_tags))
