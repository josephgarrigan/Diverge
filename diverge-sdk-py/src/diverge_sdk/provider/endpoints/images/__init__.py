"""Images: what a provider can supply, and what a caller keeps on it.

An image is the ARTIFACT, not a running container. `read` asks whether a
provider could supply one without the caller's help (from the caller's Store, or
from a registry it is configured with) and, where it can, serves its manifests,
blobs, proof, DIVERGE.md and icons. The other five are the Store: the images a
caller owns on the provider, each by its digest alone. `list` is the listing,
kept open; `push` takes one built elsewhere, from a
registry the provider uses or from the caller; `merge` makes one of the
platforms of several; `publish` sends one to a registry; `delete` destroys one.
The rules:

1. **By digest.** An image in the Store is named by its manifest digest
   and by nothing else. A caller owns a digest once.
2. **The caller's own.** No other identity can list, pull, run
   from or delete what the caller owns.
3. **Ownership is proven when it is gained.** A push from a registry takes the
   registry's bytes, verified; a push from the caller ends with the nonce check
   of `oci.prove`.
4. **One copy per blob.** A caller's delete removes its ownership, and
   the bytes go when nothing reaches them.

The Store has a capacity, nothing a caller owns is evicted, and a push it has no
room for is refused with an answer. `refusal` is
what the handlers answer on their own: a digest the caller owns no image by."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        delete as delete,
        list as list,
        merge as merge,
        publish as publish,
        read as read,
        push as push,
        refusal as refusal,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("delete", "list", "merge", "publish", "read", "push", "refusal"))
