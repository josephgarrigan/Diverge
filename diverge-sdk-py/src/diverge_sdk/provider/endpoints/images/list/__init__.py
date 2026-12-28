"""Listing the images in the caller's Store, and keeping the listing.

One question with no parameters, and a stream kept open: every image the
caller owns, the word that the listing is whole, then every change to
them (an image added by a push or a merge, changed when a push adds
platforms or a publish adds a reference, removed by a delete) until the
caller is done. Split by who SENDS: the question is in
`client`, the answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("client", "server"))
