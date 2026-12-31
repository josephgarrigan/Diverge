"""The caller half of the civilization protocol: performing every exchange.

Every endpoint under `endpoints` has a
`client.execute` that performs its exchange rather than describing
it - encodes the request, opens a scope on a
`Handle`, reads what comes
back out of the frame envelope, and hands back the civilization's answer
typed, or an error naming which layer of the machinery failed - as
every endpoint of the `provider` has one. The
civilization's exchanges take four shapes, and each is written once here;
an endpoint's executor names its own types and calls the one it is.

| shape | here | the endpoint's `execute` hands back |
|-------|------|-------------------------------------|
| one answer | `one_shot` | the response frame, whichever answer it is |
| a stream | `stream` | an `ExecuteStream` of response frames, ended by the finish |
| a stream with a cancel | `stream` and `cancel` | the stream, and a `Cancel` that ends it |
| one answer with a cancel | `pending` | a `Pending` that waits, or cancels |
| an upload | `upload` | the response frame, once every content channel the civilization opened is answered |

# The answer is the frame

A civilization response is one of several ANSWERS and one failure, and an
executor returns the whole frame: `unauthorized`, `not_found`, `InUse`
and the civilization's own `Error` are all values a caller matches, since
each is something the civilization said. An executor's error is the
absence of an answer - the request that would not encode, the
connection gone, a frame this end cannot place, a response that
would not parse - and nothing the civilization meant.

# Holding a handle

A caller holds one `Handle`
per connection, as a caller of a provider does: the connection's
`handshake` is made first, this end
dialling as its connector, and it is then split into a
`Router` that reads and the
handle that writes. A program in a container holds its handle from
its proxy instead -
`Client.civilization`
dials the loopback's `/civilization`, which the proxy serves as the civilization
protocol, presenting nothing - and is served for the container's
account. Every executor takes the handle by reference and opens its
own scope on it; any number may run at once."""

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
