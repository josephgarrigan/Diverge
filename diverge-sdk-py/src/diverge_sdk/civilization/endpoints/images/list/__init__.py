"""Listing the images in the civilization's Stores, and keeping the list. A
client asks for the images, narrowed, and the civilization sends every image
it owns in its Store on every provider the caller's `list` grants
reach that the request's filter lets through — by provider, by digest,
by when it came to be owned — one response each, provider by provider
in the order the civilization knows them and within a provider by digest,
then the word that the list is whole, and keeps the scope open: each
image added, changed or removed, as the providers' listings and the
connections change, until the client cancels, the one channel it opens
on the scope.

The rules:

1. **The civilization's Stores.** An image listed is one the CIVILIZATION owns
   on a provider: pushed there by an `images.push`, or merged there by an
   `images.merge`. The Store is the civilization's, not an account's: every
   account whose grant reaches the provider is listed the same images there.
2. **Each as the provider lists it**, with the provider it is on: its
   digest, its size, when the civilization came to own it, the platforms it
   names and the ones held, and its references. Of these, the
   platforms held and the references change.
3. **Read from what the civilization holds.** The civilization holds one listing
   of its Store on each connected provider for the connection's life
   and reads from that, so a provider on record that is not connected
   now, that has no Store, or that has not yet said its listing is
   whole, contributes nothing until it does.
4. **A count** keeps the list to the first that many that match. A
   request that says nothing is every image the grants reach. A caller
   whose grants reach none that matches is told the list is whole at
   once, and watched.

Split by who SENDS, as everywhere else. A client asks — so the
question is in `client` — and the civilization answers, so the answer is in
`server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server",))
