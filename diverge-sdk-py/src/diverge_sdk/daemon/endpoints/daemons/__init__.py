"""Remote daemons: the other daemons this daemon reaches, each record one
account of ours on one of them.

A record names the remote by the identity it answers as, the identity
of the host's this daemon presents to it, and the routes it may be
reached by, and is known by the `DaemonId` those hash to: a relay's
hops, and the daemon and route of another daemon's tool an agent
lists, are records' IDs. There are no names. `add` makes one; `get` and
`list` read them, a list kept open; `edit` changes one's description;
`delete` removes one nothing names; `tag` and `untag` change their
tags. The rules:

0. **An ID is the target.** A record's ID is the hash of what it
   reaches and as whom — see `DaemonId.of` — so it is fixed but for
   its description and tags: reaching elsewhere, or as another
   account, or by other routes, is another record, deleted and added,
   with another ID. A hop that resolves an ID resolves exactly the
   record the caller meant, or none.
1. **Several accounts.** Several records may name the same remote:
   each is another account of ours there, or the same account by other
   routes, and its ID says which.
2. **Reached through the listings.** The daemon reaches a remote
   through a connected provider whose daemons list holds the remote's
   identity — one route, a `Via` — and holds those listings open while
   it is reaching remotes, as `providers.daemons.list` holds them
   while watched. A remote that is announced on no connected provider
   is not reached.
2a. **Through the routes its record lets through.** Of those routes,
    only the ones the record's `Routes` let through are candidates,
    one chosen at random where several are; none is the remote not
    reached, with no fallback to a route the filters refuse.
3. **One connection per record**, kept while it is used and reused by
   every relay and every tool of that daemon's an agent lists."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .id import *  # noqa: F403
from .routes import *  # noqa: F403

if TYPE_CHECKING:
    from .daemon import *  # noqa: F403
    from . import (
        add as add,
        delete as delete,
        edit as edit,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

# `Daemon` is the family's record, flattened as the Rust flattens it,
# but read when first named: its creator's key names a daemon by its
# id, from this package, so loading it with the package is a cycle.
if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        ("add", "delete", "edit", "get", "list", "tag", "untag",),
        {"Daemon": "daemon", "key": "daemon"},
    )
