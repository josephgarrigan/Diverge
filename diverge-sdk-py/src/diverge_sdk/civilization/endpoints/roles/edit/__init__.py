"""Changing a role: a patch to its description and its grants. One
request, one answer. A client names a role and a patch - see
`patch` - to its editable members; the
civilization applies it, whole or not at all, and answers that the role
is as the result states, that no role has the name, forbidden, or
that it failed, and the scope finishes. Every account holding the
role is judged by the new grants from then on. A role's name does
not change: a role is reached by its name alone, so a new name is a
new role.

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
