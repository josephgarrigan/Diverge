"""Whether a request is authorized, asked of a tool's program.

A tool whose image's document says `authorizer`
(`Tool.authorizer`) answers, on
`PATH`, whether a request put to the civilization may be served. The
civilization asks the provider on a channel of the tool's run, the
provider the container's proxy, and the proxy the program. See
`authorizer` for whose tool is asked
about whose requests. The rules:

1. **One question, one answer.** One `request.Request`, and then one
   `response.Frame` and the finish.
2. **The program is sent the question's JSON** as the body of
   `POST /authorizer`, its content type `application/json`, and answers
   a `2xx` whose body is a `response.Answer`'s JSON.
3. **Anything else is an error**: a status that is not `2xx`, a body
   that is no answer, a program that cannot be reached.
4. **Nobody retries, and nobody limits how long it takes.**
5. **It is not the container's activity**, as a frontend or an API
   request is not, and the tool's log holds nothing of it."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

__all__ = ["PATH"]

PATH = "/authorizer"
"""The path of the program's server the question is put to."""

if TYPE_CHECKING:
    from . import request as request, response as response

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("request", "response"))
