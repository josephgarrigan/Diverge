"""The arguments, the template, which record of it the container is, and
the image, as the request that made the container carried them."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model
from diverge_sdk.daemon.endpoints.postgres.compartments.compartment import Kind
from diverge_sdk.daemon.key.owner import Owner
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.containers.request.which import Index, OwnerVariant
from diverge_sdk.shared.error import JsonValue

__all__ = ["Request", "REQUEST", "RequestIndex", "RequestOwner", "of"]

U64 = Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]


class RequestIndex(Model):
    """An agent's or a standalone tool's registration, the record named by
    its `index`. See `Request`."""

    arguments: JsonValue
    """The arguments, as the image defines them."""
    template: str
    """The template the container was made from, by id: an agent's agent
    template, a tool's tool template, or a dependency's dependency tool
    template, each the lowercase hexadecimal SHA-256 of the template's
    canonical bytes, as the caller that made the container names it."""
    index: U64
    """Which record of that template the container is, flat beside
    `template`: an agent's or a standalone tool's `index`. With the
    template it is the record's own name."""
    image: Image
    """The image the container runs: its manifest digest, and the
    references under which its bytes may be fetched, absent when there
    are none; the `image` of the request that made the container,
    verbatim, as the provider carried it."""
    kind: Kind
    """What kind of container it is: `agent`, `standalone_tool` or
    `dependency_tool`, which the proxy knows from the begin it was given
    and which record of the template the container is. With the members
    before it, it is everything the container's compartments are named
    from, see `container_proxy.inside.role_name`."""

    @property
    def which(self) -> Index:
        """Which record of the template, as `shared.containers.request.Which`."""
        return Index(index=self.index)


class RequestOwner(Model):
    """A dependency tool's registration, the record named by its `owner`.
    See `Request`."""

    arguments: JsonValue
    template: str
    owner: Owner
    """Which record of that template the container is, flat beside
    `template`: a dependency tool's `owner`. An agent names its own
    `instance` dependency tool by the dependency's template and the owner
    `{"agent":{"template":...,"index":...}}` that its own two members
    make."""
    image: Image
    kind: Kind

    @property
    def which(self) -> OwnerVariant:
        """Which record of the template, as `shared.containers.request.Which`."""
        return OwnerVariant(owner=self.owner)


Request = RequestIndex | RequestOwner
"""What the program is handed once: the `arguments` of the request that
made the container, typed to the same depth for the same reason (a JSON
value, because the image defines what it takes, and what the value may
be is the image's `/.diverge/DIVERGE.md`, which the proxy reads and the
program is never asked for); the id of the template the container was
made from, so that a program knows which template it is an instance of;
which record of that template it is, so that a program can name itself,
and what is its own, in whatever it asks of the caller; and the image the
container runs, so that a program knows which image it runs as. The image
is the provider's to supply: it is the `image` of the request that made
the container, which the provider deployed the container from and
carries to the proxy on its begin, and the proxy hands it on here.

`Which` is flat beside `template`, so the request is the members
extended per variant, in the Rust's member order (`arguments`,
`template`, `index` or `owner`, `image`, `kind`)."""

REQUEST: TypeAdapter[Request] = TypeAdapter(Request)


def of(arguments: JsonValue, template: str, which: Index | OwnerVariant, image: Image, kind: Kind) -> Request:
    """The request of these members, `which` laid flat."""
    if isinstance(which, Index):
        return RequestIndex(arguments=arguments, template=template, index=which.index, image=image, kind=kind)
    return RequestOwner(arguments=arguments, template=template, owner=which.owner, image=image, kind=kind)
