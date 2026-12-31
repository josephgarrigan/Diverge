"""`POST /register`: the arguments, the template, which record of it the
container is, and the image, told to the program once.

The proxy sends the `request.Request` JSON - the arguments the
container was made with, the id of the template it was made from,
which record of that template it is, and the image it runs, which the
provider supplies - before anything else it asks of the program - an
agent's first loop, a tool server's first exchange. A `2xx` is the
arguments held for the container's life, whatever its body, which is
not read. A non-`2xx` is the image refusing the arguments, in its own
words, and the proxy answers the provider's begin with them. The program
refuses a second registration whatever
it carries (`{"kind":"registered"}`, `409`), and an agent's `/run`
before the first (`{"kind":"unregistered"}`).

A program may ask the civilization, and call its tools, the moment it
has answered: the proxy holds what it asks until the container has
begun, and a tool asked for before the agent's start has deployed it
is waited for, and not refused for coming early. A program that asks before it
answers, and withholds its answer for the reply, waits on itself: the
reply does not come."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request",))
