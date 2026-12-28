"""The image, as the registry holds it."""

from __future__ import annotations

from diverge_sdk._model import Model
from diverge_sdk.civilization.agent_log.identity import Identity
from diverge_sdk.shared.containers.request.reference import Reference

__all__ = ["Published"]


class Published(Model):
    """The image published: the registry holds it under the repository named,
    with every tag asked for."""

    provider: Identity
    """The provider it was done on, and in whose Store of the civilization's the
    image is: the one the request named, or the one the civilization picked."""
    digest: str
    """The manifest digest the registry holds it by, `<algorithm>:<hex>`: a
    part's own digest where one part was published as it is, the merged
    image's otherwise. It is `<registry>/<name>@<digest>` there from now
    on."""
    created: bool
    """Whether this request made the image in the civilization's Store on the
    provider. `true`: the civilization owned no image of the digest there
    before, and it was brought in, or merged, by this request. `false`: it
    was there already."""
    reference: Reference
    """Where it went, as the request named it."""
    tags: list[str]
    """The tags put on it there, as the request named them."""
