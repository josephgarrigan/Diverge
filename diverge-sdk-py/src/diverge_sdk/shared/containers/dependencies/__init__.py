"""The dependencies a container declares, asked of the caller: each a
tool container, as a template the caller deploys unread: the one shape
a tool template has, however a tool comes to be made from it.

An AGENT container's program answers its registration with the tools it
depends on, each a `Template`: a tool container the caller runs, by its
image (a digest, and where its bytes may be fetched), what it is given
beyond what the image needs, its arguments, the provider it runs on and
the volumes it mounts where it names them, and the agent's files and
directories the caller serves live into a lazy tool of one agent; named
by its id, the hash of its canonical bytes. What kind of tool it is, is
not the declaration's to say: the image's own document says how it is
kept running, how far it is shared, and the memory and the disk it
needs. The provider carries the list to the caller in one
`registration` ask on the run scope, and the caller deploys each before
it answers.

A TOOL container has no dependencies: its program may answer its
registration with a list, and its proxy ignores it. Only an agent has
dependencies. A dependency's own container is a tool container,
registered like any other.

A `Template` is the daemon's tool template as well: a declaration makes
the template where the daemon has none, and one a request makes (see
`daemon.endpoints.tools.templates`) is the same template, by the same
id.
"""

from .mount import *  # noqa: F403
from .template import *  # noqa: F403
