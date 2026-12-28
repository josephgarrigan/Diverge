"""What the civilization attests under `_meta`, as types: written by the
civilization, read by the container on the other side.

One object under `KEY`, tagged `kind`: the `Caller` on a request, the
`Tool` on an answer: one or the other, which side the `_meta` is on
saying which, so there is no union to read and no ambiguity.

The caller is who the civilization established, never who the request says:
from inside the harness, the `Agent` whose container sent the call,
with its image and its key (`agent`); from outside, a client reaching
the tool by a frontend request or an API request, by the identity the
civilization established at its handshake (`client`). The tool is this
civilization's own word on everything the tool answers: its `kind`
`tool`, with the image its container was made from, the template it
was made from and whose it is. A stamp from outside is never trusted,
either way.

The two sides read differently. A tool container receives every
request and every notification of a caller's session carrying that
caller: `request` reads a request's
`_meta` as the `Caller`. An agent container receives the answers, each
carrying the answering tool: `response` reads an answer's `_meta` as
the `Tool`. Either read refuses a `_meta` the civilization did not attest
that way, with the `Error`.
"""

from .agent import *  # noqa: F403
from .attested import *  # noqa: F403
from .caller import *  # noqa: F403
from .error import *  # noqa: F403
from .request import *  # noqa: F403
from .response import *  # noqa: F403
from .tool import *  # noqa: F403
