"""The image, owned already."""

from __future__ import annotations

from diverge_sdk._model import Model

__all__ = ["Exists"]


class Exists(Model):
    """The civilization already owns the digest in its Store on the provider:
    nothing was pushed, nothing moved, and the image there is the one
    named. The provider's `Exists`, as it gave it."""

    digest: str
    """The manifest digest, `<algorithm>:<hex>`, as the request named it."""
