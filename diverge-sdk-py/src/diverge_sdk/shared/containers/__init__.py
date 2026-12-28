"""What a container scope is made of, whichever kind it is.

`provider.endpoints.containers` has two families and two scopes (an
agent container's run and a tool container's run) and the two differ in
one exchange apiece. Everything else (asking for a container, reading
and writing its files, watching its tree, the connections and asks the
container makes back toward the caller) is the same wire in both, so it
is defined once here and each scope's frames wrap or alias it.

`request` is the part of asking for a container that does not vary between the
kinds: the image, the limits, the arguments. What a run answers with is
`response`: its id. The rest is what happens once a container exists, split by
who asks.

The CALLER asks the container: `read` one file out, `write_path` one file in
(its content on a channel the provider opens), `write_bytes`, `transfer` one
file into another container it is running, and `filetree` for its filesystem;
`exec` one command run in it, its output streamed; a `terminal`, an interactive
shell on a pseudo-terminal; its `frontend` and its `api`; its `usage`; and
`enqueue`, a batch for the agent.

The CONTAINER asks the caller, through the provider: `postgres` carries each
database connection it opens, `civilization` a frame of the program's
civilization connection; and once, before the id, its `registration` (the
`dependencies` it declared and the permissions it holds).  `info`, `icon` and
`oci` are what an image says of itself and its bytes, asked on the image's
own scope; `structured_decisions` is the other thing an agent may be asked,
beside chat.

`shared.filetree` and `shared.mcp` stay beside this module rather than
inside it: each is ridden by something that is not a container scope.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        api as api,
        civilization as civilization,
        dependencies as dependencies,
        enqueue as enqueue,
        exec as exec,
        filetree as filetree,
        frontend as frontend,
        icon as icon,
        info as info,
        oci as oci,
        postgres as postgres,
        read as read,
        registration as registration,
        request as request,
        response as response,
        structured_decisions as structured_decisions,
        terminal as terminal,
        transfer as transfer,
        upload as upload,
        usage as usage,
        write_bytes as write_bytes,
        write_path as write_path,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            'api', 'civilization', 'dependencies', 'enqueue', 'exec', 'filetree', 'frontend', 
            'icon', 'info', 'oci', 'postgres', 'read', 'registration', 'request', 'response',
            'structured_decisions', 'terminal', 'transfer', 'upload', 'usage', 'write_bytes', 'write_path',
        ),
    )
