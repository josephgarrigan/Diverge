"""Registering a container with its caller: what its program declared
at registration, asked of the caller.

A container's program answers its registration with two things: the
tools it depends on (each a `dependencies.Template`, an agent's alone)
and the permissions it holds over the civilization, each a
`permission.Grant`, an agent's or a tool's. The proxy carries them on
the begin's `Begun`; the provider, when either is non-empty, opens one
channel on the run scope with `request.Request` (both verbatim, with
the run's id) and the caller answers with one `response.Frame`:
deployed, or an error in its own words; then the channel finishes, and
only then does the provider send the id. The run ends, the container
stopped, on anything but a deploy. A program that declares neither is
never asked about, and its id follows at once.

What the caller does with the ask is its own: it deploys each
dependency, holds the program to its permissions, and answers. The
provider carries and does not read any of it. Later activations of the
same container take no new registration.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        request as request,
        response as response,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('request', 'response', ))
