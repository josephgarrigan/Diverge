"""`POST /register`: the arguments, the template, which record of it the
container is, and the image, told to the program once; the dependencies
and the permissions, answered once.

The proxy sends the `request.Request` JSON (the arguments the container
was made with, the id of the template it was made from, which record of
that template it is, and the image it runs, which the provider supplies)
before anything else it asks of the program: an agent's first loop, a
tool server's first exchange. A `2xx` is the arguments held for the
container's life, and its body is the `response.Response` JSON: the
tool templates the program depends on, and the permissions it
holds over the civilization. The proxy carries both to the provider, and the
provider has the caller deploy the dependencies and hold the program to
the permissions before the container's id goes out. A non-`2xx` is the
image refusing the arguments, in its own words, and the proxy answers the
provider's begin with them; so is a `2xx` whose body is not the
response. The program refuses a second registration whatever it carries
(`{"kind":"registered"}`, `409`), and an agent's `/run` before the first
(`{"kind":"unregistered"}`).

A program may ask the civilization, and call its tools, the moment it has
answered: the civilization serves nothing the program asks until the
registration is done (the permissions held, every dependency on record
and deployed) and then serves what waited, in order. So a request made
of a dependency declared a moment before is answered by that dependency,
and is not refused for coming early. A program that asks before it
answers, and withholds its answer for the reply, waits on itself: the
reply does not come."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request", "response"))
