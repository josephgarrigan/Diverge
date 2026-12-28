"""The other end, verified."""

from __future__ import annotations

from pydantic import ConfigDict

from diverge_sdk._model import Model

__all__ = ["Peer"]


class Peer(Model):
    """The identity the other end's token established: its issuer and its
    subject, as its `Authenticator` verified them. The one identity of
    every party: a civilization's account, a provider a civilization is connected
    to, a civilization a provider serves. On the wire, as JSON,
    `{"issuer": ..., "subject": ...}`."""

    model_config = ConfigDict(frozen=True)

    issuer: str
    """The token's `iss`."""
    subject: str
    """The token's `sub`."""

    def __str__(self) -> str:
        return f"`{self.subject}` at `{self.issuer}`"
