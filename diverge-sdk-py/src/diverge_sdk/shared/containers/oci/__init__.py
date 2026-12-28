"""An image's bytes by digest, and the proof: the asks a provider and its
caller exchange over one image (a manifest by digest, a blob by
digest, and the nonce check over the whole) and whether the caller
holds the image at all, `has`, as far as the civilization's answers reach
into them, which is the civilization's `images::read` scope. The image is
never in an ask: it is the one the scope carrying the ask names. No
tags cross, no offsets, no errors: an ask not answered is the empty
finish."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        blob as blob,
        has as has,
        manifest as manifest,
        prove as prove,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('blob', 'has', 'manifest', 'prove', ))
