"""Exposing a tool's frontend or API to the public.

A tool template names what of a tool made from it is to be reached at a
public URL, as a list of `Expose`: one door of the tool's program, and optionally the
provider that serves the URL and the last part of the URL. The civilization
keeps each one open on a provider that offers `expose`, and answers
every request the provider forwards by sending it to the tool's door.
What each came to is an `Exposure`, which a get and a list of the tool
answer. The rules:

1. **An exposure lasts as long as its tool is there to expose**, its
   container running or not: while an agent has the tool, declared or
   listed.
2. **The provider** is the one the entry names, and no other. Of an
   entry that names none it is picked once: one at random among those
   that are connected and offer `expose`. The pick is kept on no record.
3. **The path** is the one the entry names; else thirty-two lowercase
   hexadecimal characters, the beginning of a hash of the door and of
   what names the tool once and for all: its template and its owner, an
   owning agent by its template and its index. Only a tool whose image's
   scope is `template` may have a path named: no agent is given a tool of an
   `instance` image whose template names one.
4. **A request wakes the tool**, and holds it up while it lasts.
5. **The caller is the public**: `Caller` `public`, and no grant is
   judged.
6. **An exposure that is not open is shown closed**, its reason in its
   `Exposure`.
7. **No two alike in one list**: at the same path, their providers
   possibly the same.
8. **No two at one place, in all the civilization.** An agent's registration
   that would put a tool at a place another has is refused, whole, and
   so is an attach of such a tool. A tool nothing
   has holds no place.
9. **A tool that is not exposed has failed**: declared, listed, started
   and served only where every exposure of its is open."""

from .door import *  # noqa: F403
from .expose import *  # noqa: F403
from .exposure import *  # noqa: F403
