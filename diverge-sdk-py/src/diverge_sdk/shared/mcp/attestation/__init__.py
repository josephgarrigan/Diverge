"""What the daemon attests under `_meta`, as types: written by the
daemon, read by the container on the other side.

One object under `KEY`, tagged `kind`: the `Caller` on a request, the
`Tool` on an answer: one or the other, which side the `_meta` is on
saying which, so there is no union to read and no ambiguity.

The caller is who the daemon established, never who the request says:
from inside the harness, the `Agent` whose container sent the call,
with its image and its key (`agent`); from outside, a client reaching
the tool over a connect, by nothing but the identity the daemon
established at its handshake (`client`). The tool is this daemon's
own word on everything the tool answers: its `kind` `tool`, with the
image its container was made from, the template it was made from and
whose it is; a tool this daemon runs and a tool another daemon runs one
shape, told apart by the owner; what this daemon cannot see of another
daemon's tool (its image, its template) the daemon that runs it told
once, in the answer that opened the connect, and this daemon attests it
as its own stamp. A stamp from outside is never trusted, either way.

The two sides read differently. A tool container receives the four
requests, each carrying the caller: `request` reads a request's
`_meta` as the `Caller`. An agent container receives the answers, each
carrying the answering tool: `response` reads an answer's `_meta` as
the `Tool`. Either read refuses a `_meta` the daemon did not attest
that way, with the `Error`.
"""

from .agent import *  # noqa: F403
from .attested import *  # noqa: F403
from .caller import *  # noqa: F403
from .error import *  # noqa: F403
from .request import *  # noqa: F403
from .response import *  # noqa: F403
from .tool import *  # noqa: F403
