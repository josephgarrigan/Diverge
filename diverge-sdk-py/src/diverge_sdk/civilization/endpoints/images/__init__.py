"""Images: named by digest, never held.

An image is no record of the civilization's. A request names one by its
`Image` — the digest that is the image, and the references that say
where its bytes may be — and the civilization reaches it through what it
does hold: a provider, or a remote civilization, that can supply it.

`push` puts one, built elsewhere, into the civilization's Store on a provider
the client names, so that every container the civilization runs on that provider
can name its digest: from a registry the provider uses, or from the client,
which the provider asks for it through the civilization. `list` is what the
civilization owns in its Stores, provider by provider, kept open; `get` is one
of them, as the list would report it. `delete` takes one out of the Store, or
some of its platforms. `publish` sends one or more to a registry as one image,
bringing onto a provider what it lacks and merging first where there are
several. `merge` makes one image of the platforms of several, in the Store. The
civilization keeps no word about an image and passes none to a provider: what an
image is, the image says, in its own DIVERGE.md. The six are held by the images
grant, each reaching the providers its `within` lets through.

`read` is the image itself: whether the civilization can supply it, from a
provider or a remote civilization it asks, and, where it can, everything
read of it on one scope — its manifests, its blobs, its proof, and its
DIVERGE.md, which says what the arguments of a container of it may be.
It is reached by the `read` action of the `providers` and `civilizations`
grants, over the sources it asks, and by no action of the images
grant: see `grant.images`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        delete as delete,
        get as get,
        list as list,
        merge as merge,
        publish as publish,
        push as push,
        read as read,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("delete", "get", "list", "merge", "publish", "push", "read",))
