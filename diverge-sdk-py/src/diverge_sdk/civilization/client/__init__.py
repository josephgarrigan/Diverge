"""The caller half of the civilization protocol: performing every exchange.

Every endpoint's `execute` performs its exchange rather than describing
it: encodes the request, opens a scope on a `Handle`, reads what comes
back out of the frame envelope, and hands back the civilization's answer
typed. The shapes:

| shape | here | hands back |
|-------|------|------------|
| one answer | `one_shot` | the response frame, whichever answer it is |
| a stream | `stream` | an `ExecuteStream` of response frames, ended by the finish |
| a stream with a cancel | `stream` and `cancel` | the stream, and a `Cancel` that ends it |
| one answer with a cancel | `pending` | a `Pending` that waits, or cancels |
| an upload | `upload` | the response frame, once every content channel the civilization opened is answered |

THE ANSWER IS THE FRAME. A civilization response is one of several answers and
one failure, and an executor returns the whole frame: `forbidden`,
`not_found` and the civilization's own `error` are values a caller matches,
since each is something the civilization said. An executor's error is the
absence of an answer. Cancelling the task that awaits an answer lets go
of its scope, which sends the request's cancel where it has one.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .cancel import *  # noqa: F403
from .error import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        cancel as cancel,
        one_shot as one_shot,
        pending as pending,
        stream as stream,
        upload as upload,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("cancel", "one_shot", "pending", "stream", "upload"))
