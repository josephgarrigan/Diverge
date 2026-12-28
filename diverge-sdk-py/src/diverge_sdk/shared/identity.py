"""Who a party is."""

from __future__ import annotations

from diverge_sdk.wire.handshake.peer import Peer

__all__ = ["Identity"]

Identity = Peer
"""A party's identity: the `(issuer, subject)` its token establishes
(a civilization's account, a provider, a civilization a provider serves). The
handshake's `Peer`, by the name the endpoints use for it, as in the
Rust. On the wire, `{"issuer":...,"subject":...}`."""
