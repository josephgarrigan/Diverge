"""Providers: the records of the providers the civilization works with.

A provider is where containers run and images are kept. Which providers the
civilization works with is its records', kept in its database: one per provider
`Identity`, each with the `Direction` its connection is made in — the provider
dials the civilization, from the IPs it may, or the civilization dials it — and
whether it is enabled. The rules:

1. **By identity.** Whichever end dialled, the mutual handshake
   establishes the provider's identity, and the civilization works with a
   provider only when that identity has an enabled record whose
   direction is the one the connection was made in.
2. **Any number of connections.** The civilization keeps a pool of
   connections to each provider, between the `min` and the `max` of
   its `connections` settings, and puts each thing it asks on one drawn
   at random, the likelier the more room it has. To a provider it dials
   it opens them itself,
   ahead of need, and closes those left unused; a provider that dials
   the civilization opens as many as it will, and the civilization uses every one.
   All of them are the one provider, which is connected while there is
   at least one.
3. **Changes take effect at once.** `add` dials an outgoing provider;
   `edit` closes a connection only when the record's `ips` no longer
   admit its source address, and takes down the runs on that
   connection alone; `enable` dials or admits it again; `disable`
   stops the dials, refuses a dial in, closes every connection, and
   takes down every run on the provider, each run's log keeping the
   reason.
4. **A delete stops nothing.** `delete` forgets only a disabled provider that no
   tool template's `expose` names. 5. **A provider carries nothing between
   civilizations.** A provider runs this civilization's containers, keeps its
   images, and exposes its tools. Another civilization is not reached through
   one: see `civilization.endpoints.civilizations`.

`get` answers one provider by its identity, and `list` lists them,
each with where the civilization stands with it; `tag` and `untag` change
their tags.

# Where the civilization stands with each

A list or a get reports the civilization's `Status` with the provider: no
connection; one the civilization uses, with the version and the capabilities
the provider answered its `info` ask, cached for the connection's
life; or one the civilization holds open and never uses, the provider's
version not being the civilization's. The civilization asks a provider nothing its
capabilities exclude, and counts it connected only once the answer is
cached. Beside the status, an item carries the provider's latest
`capacity` answer, which the civilization polls for and caches; a list kept
open hears each new answer as the item changed."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .direction import *  # noqa: F403
from .ip import *  # noqa: F403
from .status import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        add as add,
        delete as delete,
        disable as disable,
        edit as edit,
        enable as enable,
        get as get,
        list as list,
        tag as tag,
        untag as untag,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("add", "delete", "disable", "edit", "enable", "get", "list", "tag", "untag",))
