"""What an end supplies to the handshake."""

from __future__ import annotations

from dataclasses import dataclass
from ipaddress import IPv4Address, IPv6Address
from typing import Protocol

from .peer import Peer

__all__ = ["Signer", "Presented", "Judged", "Authenticator"]


class Signer(Protocol):
    """What signs as an identity: the private half of the key the
    identity's token is bound to, kept wherever its holder keeps it. The
    handshake asks it for one signature, and never for the key."""

    async def sign(self, message: bytes) -> bytes:
        """The ML-DSA-87 signature of `message`, FIPS 204 Algorithm 2,
        `ML-DSA.Sign`, pure, with the empty context: its `SIGNATURE_LEN`
        bytes, encoded as Algorithm 26 encodes one."""
        ...


@dataclass(frozen=True, slots=True, repr=False)
class Presented:
    """What an end presents: its token, the public key the token is bound
    to, and what signs with that key's private half. The three go
    together: a token presented with another key, or a key with a signer
    of another, proves nothing, and the other end closes."""

    token: str
    """The token: an access token bound to `key` as RFC 9449 binds one,
    its `cnf.jkt` the key's thumbprint."""
    key: bytes
    """The ML-DSA-87 public key the token is bound to: its
    `PUBLIC_KEY_LEN` bytes."""
    signer: Signer
    """What signs with that key's private half."""

    def __repr__(self) -> str:
        """The token is a credential, and never shown: not in a repr, a
        log or an error."""
        return f"Presented(token=<hidden>, key={self.key.hex()}, signer={type(self.signer).__name__})"


@dataclass(frozen=True, slots=True)
class Judged:
    """The other end, judged: the identity its token establishes, and the
    thumbprint of the key the token is bound to, which the handshake then
    holds the other end's key to."""

    peer: Peer
    """The identity."""
    thumbprint: bytes
    """The thumbprint the token names in its `cnf.jkt`: thirty-two
    bytes; see `thumbprint`."""


class Authenticator(Protocol):
    """An end's own side of the handshake: its token and its key to
    present, and its judgment of the other end's token. One protocol for
    both ends, because both do both: the connector presents and then
    verifies, the connectee verifies and then presents.

    A raise is a reason for the caller's log. It never reaches the wire:
    a failed handshake is a close, and nothing else."""

    async def present(self) -> Presented:
        """This end's token, good for presenting now, the key it is bound
        to, and what signs with that key: those of the identity it
        connects as or answers as. Raises when this end holds no such
        identity, or cannot get a token for it."""
        ...

    async def verify(self, token: str, address: IPv4Address | IPv6Address) -> Judged:
        """The other end's `token`, presented from `address`, judged: the
        identity it establishes and the thumbprint it names, or a raise
        with why it is not accepted. A token bound to no key is not
        accepted. The handshake, not this, then checks that the key the
        other end sent is the one named, and that the other end holds
        it. `address` is the unspecified `0.0.0.0` where the transport
        does not say."""
        ...

    async def abandon(self, peer: Peer) -> None:
        """The handshake failed after `verify` accepted `peer`: whatever
        this end took for `peer` in accepting it, where an authenticator
        takes anything, is let go. Called at most once per handshake,
        and only after `verify` returned; a handshake that completes
        never calls it. An authenticator that takes nothing does
        nothing here; one that subclasses this protocol inherits that."""
        del peer
