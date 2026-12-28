"""A program's own side of the handshake."""

from __future__ import annotations

import os
from typing import TYPE_CHECKING

from ._claims import claims
from .identities import Identities
from .name import Name
from .verify import KeySets, VerifyError

if TYPE_CHECKING:
    from diverge_sdk.wire.handshake.authenticator import Judged, Presented
    from diverge_sdk.wire.handshake.peer import Peer

__all__ = ["VALID_FOR", "Own"]

VALID_FOR = 60
"""How long a token presented in a handshake is good for, at least, in
seconds: one that would expire sooner is refreshed first."""


class Own:
    """A program's own identity -- the one it is, whose token it
    presents on every connection it accepts -- and the cache it
    verifies other ends' tokens by.

    What a civilization's or a provider's `Authenticator` is built on:
    `present` is its half of a handshake, and `claimed` and
    `verify_from` are the parts of its judgment every program shares,
    between which each asks whom it admits. The rules:

    1. **Presenting.** The token presented is the access token of the
       identity `own`, bound to the identity's key on this host as RFC
       9449 binds one, good for longer than `VALID_FOR` -- refreshed
       first where it is not -- and with it that key, whose public half
       is sent and whose private half the handshake signs with. A
       program with no identity presents nothing, and so completes no
       handshake it answers.
    2. **Trusting.** There is no list of issuers. A program reads whom a
       token claims to be -- `claimed`, unsigned -- and decides whether
       it could admit that identity at all; only then is the token's
       issuer trusted, for that token alone, and its key set fetched. A
       token claiming an identity the program would not admit makes it
       fetch nothing.
    3. **Verifying.** Another end's access token is verified by the
       `KeySets`, trusting the one issuer rule 2 arrived at, with no
       audience asked for; its `(issuer, subject)` is the `Peer`
       answered, with the thumbprint of the key the token is bound to,
       which the handshake holds the other end's key to. A token bound
       to no key is refused.

    A raise is a reason for a log.
    """

    __slots__ = ("_identities", "_own", "_key_sets")

    def __init__(self, identities: Identities, own: Peer | None, key_sets: KeySets) -> None:
        """Made by `new`."""
        self._identities = identities
        self._own = own
        self._key_sets = key_sets

    @staticmethod
    async def new(root: str | os.PathLike[str], own: Peer | None, key_sets: KeySets) -> Own:
        """The program's identities at `root`, `own` the one it is -- or
        none -- verifying by `key_sets`."""
        return Own(await Identities.open(root), own, key_sets)

    def identities(self) -> Identities:
        """Every identity on the host, as the program opened them: what
        a listing of them reads."""
        return self._identities

    def identity(self) -> Peer | None:
        """The identity this program is, where it has one."""
        return self._own

    async def present(self) -> Presented:
        """This program's token and its key -- see rule 1. A program
        with no identity raises `LookupError`."""
        if self._own is None:
            raise LookupError("this program has no identity")
        return await self.present_as(Name(self._own.issuer, self._own.subject))

    async def present_as(self, name: Name) -> Presented:
        """The access token of the identity `name`, one of the host's,
        good for longer than `VALID_FOR`, and that identity's key: what
        is presented to a remote civilization as the account of ours a record
        of it names, whatever `own` is."""
        from diverge_sdk.wire.handshake.authenticator import Presented

        token, key = await self._identities.presentation(name, VALID_FOR)
        return Presented(token=token.expose(), key=key.public(), signer=key)

    def claimed(self, token: str) -> Peer:
        """Whom another end's `token` claims to be, its signature unread
        -- see rule 2. Nothing is fetched, and nothing is established:
        the answer is only what to ask about before `verify_from`. A
        token that is no JWT, or names no issuer or no subject, is
        `VerifyError` `malformed`."""
        from diverge_sdk.wire.handshake.peer import Peer

        read = claims(token)
        if read is None or read.iss is None or read.sub is None:
            raise VerifyError("malformed")
        return Peer(issuer=read.iss, subject=read.sub)

    async def verify_from(self, token: str, issuer: str) -> Judged:
        """Another end's `token`, verified as rule 3 verifies one,
        trusting `issuer` alone."""
        from diverge_sdk.wire.handshake.authenticator import Judged
        from diverge_sdk.wire.handshake.peer import Peer

        verified = await self._key_sets.verify(token, lambda trusted: trusted == issuer, None)
        return Judged(peer=Peer(issuer=verified.issuer, subject=verified.subject), thumbprint=verified.thumbprint)

    def __repr__(self) -> str:
        return f"Own({self._own!r})"
