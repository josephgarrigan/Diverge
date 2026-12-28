"""Remote civilizations: the other civilizations this civilization reaches, each record one
account of ours on one of them.

A record names the remote by the identity it answers as, the identity
of the host's this civilization presents to it, and the address it is
dialled at, and is known by the `CivilizationId` the two identities hash to:
a relay's hops are records' IDs. There are no names. `add` makes one;
`get` and `list` read them, a list kept open; `edit` changes one's
description and its address; `delete` removes one nothing names; `tag`
and `untag` change their tags. The rules:

0. **An ID is the target.** A record's ID is the hash of what it
   reaches and as whom — see `CivilizationId.of` — and of nothing else:
   reaching another civilization, or as another account, is another record,
   with another ID. Its address is no part of it, so a record keeps
   its ID wherever its civilization is dialled. A hop that resolves an ID
   resolves exactly the record the caller meant, or none.
1. **Several accounts.** Several records may name the same remote:
   each is another account of ours there, and its ID says which. One
   remote as one account is one record.
2. **Dialled, at its address.** The civilization reaches a remote by
   dialling the record's `address` itself and making the handshake
   (see `wire.handshake`) as the record's `identity`, admitting at the
   other end the record's `civilization` and nobody else. No provider is
   asked, and none carries the connection. A remote that is not
   dialled at its address is not reached: a civilization that is to be
   reached is one that can be dialled.
3. **A pool of connections, kept.** For every record with an address
   the civilization keeps connections open to the remote, between the `min` and
   the `max` of its `connections` settings, whether or not anything uses them,
   and dials again five seconds after a dial that failed. Every relay and every
   image looked for there is put on a connection drawn at random, the likelier
   the more room it has, beside whatever else it carries, and ends without
   ending the connection. A connection that is lost ends everything that was on
   it. A record's `connections` is how many are open now.
4. **The address is not checked when it is given.** It is whatever
   the caller wrote — `host:port`, or a URL with a scheme of its own —
   and is dialled from the moment the record has it. One that is
   empty, or that nothing answers at, is the remote not reached: a
   record with no connection. An address that is edited is where the
   next connection is dialled, and the connections dialled at the one
   before are closed once nothing is open on them — or at once, where
   the `max` of the civilization's `connections` leaves no room for others
   beside them."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .id import *  # noqa: F403

if TYPE_CHECKING:
    from .civilization import *  # noqa: F403
    from . import (
        add as add,
        delete as delete,
        edit as edit,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

# `Civilization` is the family's record, flattened as the Rust flattens it,
# but read when first named: its creator's key names a civilization by its
# id, from this package, so loading it with the package is a cycle.
if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        ("add", "delete", "edit", "get", "list", "tag", "untag",),
        {"Civilization": "civilization", "key": "civilization"},
    )
