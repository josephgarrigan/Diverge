"""Listing the civilization's identities. One request, one answer: every
identity signed in at the civilization that the filter lets through
and the grants reach, each with its tags, in order - or forbidden, or
a failure - and the scope finishes. The files are not watched, so the
answer is a snapshot.

Split by who SENDS, as everywhere else. A client asks - so the
question is in `client` - and the civilization answers, so the answer is
in `server`. Neither side holds both halves of the exchange."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
