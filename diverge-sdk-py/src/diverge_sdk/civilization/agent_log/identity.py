"""Who a provider is."""

from __future__ import annotations

from diverge_sdk.shared.identity import Identity as _Identity

__all__ = ["Identity"]

Identity = _Identity
"""A provider's identity: the `(issuer, subject)` its token established
in the handshake, whichever end dialled: see `shared.Identity`."""
