"""The image's own word on what its arguments may be:
`/.diverge/DIVERGE.md`, read of the image and answered on the image's
own scope.

Every container image ships one file in the folder `.diverge` at the
root of its filesystem, `/.diverge/DIVERGE.md`: a frontmatter between
two `---` lines that is one JSON object (`type`, `agent` or `tool`;
`name`, what the image calls itself, as `named` states; `description`,
what it is, in one line; `schema`, the JSON Schema of the arguments
the image's program accepts; `memory` and `disk`, what a container of
the image needs, in bytes; in an agent's, `chat` and
`structured_decisions`, each `false` or what the agent says of itself,
at least one of them said; in both, `mode`, how its agents or its tools
are kept running (`Mode`); in a tool's, `scope`, and perhaps `frontend`
and `api`; and no member besides) and then a markdown body:
what the image runs. `Document` is that file parsed, and `parse`
states the rules; `render` writes one back, so that one shape is
written and read. The image's icons are files beside this one: see
`icon`. No file of the folder is read past `MAX_BYTES`.

On an `images::read` scope that holds the image, the caller opens a
channel that carries nothing, and the provider answers with one
`response.Frame`: the document, parsed; that the image ships none; an
error; or that it is too large. Then the finish.

The schema is the ARGUMENTS', not the request's: the arguments are the
image's to define, and the document is how the image says what it
takes.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .agent import *  # noqa: F403
from .chat import *  # noqa: F403
from .document import *  # noqa: F403
from .false_or import *  # noqa: F403
from .limit import *  # noqa: F403
from .modalities import *  # noqa: F403
from .modality import *  # noqa: F403
from .mode import *  # noqa: F403
from .name import *  # noqa: F403
from .parse_error import *  # noqa: F403
from .scope import *  # noqa: F403
from .structured_decisions import *  # noqa: F403
from .tool import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('response', ))
