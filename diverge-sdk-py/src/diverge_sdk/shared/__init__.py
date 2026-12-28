"""What more than one endpoint is made of.

Nothing here is something a client can ask for. An endpoint is a scope
somebody opens; these are the pieces several of them turn out to be
built from, factored out so that one definition serves all of them.

`mcp` is the five exchanges an MCP server answers, each one typed and
each one its own channel. `filetree` is a live filesystem view, and
the fold that keeps one current. `listing` is a list stream's
vocabulary and the list a consumer keeps from it. `containers` is
everything the three container scopes have in common. `permission` is
what a grant is made of. `description` is one short line of plain
text: what an image is described by. `canonical` is the one form a
value is hashed in. `platform` is the string an image's platform is
named by;
`base64` and `nullable` how bytes and a clearable member ride JSON.
`relay` is the member every civilization request may carry. `error` is the
one failure every endpoint answers with. `Identity` is at this level,
as the Rust flattens it.

They live here rather than beside whichever endpoint used them first
because a shape defined twice is two shapes that agree until they do
not, and the folds are exactly the kind of thing that would stop
agreeing quietly.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

from .identity import *  # noqa: F403

if TYPE_CHECKING:
    from . import (
        base64 as base64,
        canonical as canonical,
        containers as containers,
        description as description,
        error as error,
        filetree as filetree,
        listing as listing,
        mcp as mcp,
        nullable as nullable,
        permission as permission,
        platform as platform,
        relay as relay,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('base64', 'canonical', 'containers', 'description', 'error', 'filetree', 'listing', 'mcp', 'nullable', 'permission', 'platform', 'relay', ))
