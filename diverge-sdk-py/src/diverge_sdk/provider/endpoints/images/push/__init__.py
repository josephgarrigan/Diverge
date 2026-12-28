"""Pushing an image into the caller's Store.

A caller names an image (its digest, and the references under which its bytes
may be fetched); the provider takes the image, keeps its own copy, and the
caller owns it in its Store from then on. Where the image comes from, in order:

1. **Already owned.** A digest the caller owns in its Store, holding
   every platform named, is not pushed again: `exists`, and nothing
   moves.
2. **A registry the provider uses.** A reference naming a registry its
   policy lists, which serves the digest: the provider fetches it from
   there, verifies every byte against its digest, and the answer's
   source is `registry`. No nonce check: the caller supplied nothing.
3. **The caller.** Otherwise the provider asks the caller on this
   scope's channels, exactly as a run does: the manifest by digest, then
   every blob it does not already hold, each verified against its digest,
   with a `blob` progress answer per blob pulled; then, always, the nonce
   check of `oci.prove`. A pass is the image owned, with the source
   `client`; a failure is `proof_failed`, and the provider removes what
   the attempt brought in.
4. **Otherwise** the image is `unavailable`.

Capacity is checked before any byte moves, from the sizes the manifest
declares; a push the Store has no room for is `insufficient_capacity`,
with nothing moved. Split by who SENDS: the request, the answers to the
provider's asks and the executor are in `client`; the asks and the
answers in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
