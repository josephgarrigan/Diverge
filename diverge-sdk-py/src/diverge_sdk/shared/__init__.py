"""Shapes that more than one endpoint is made of.

Nothing here is something a client can ask for. An
`endpoint` is a scope somebody opens; these are
the pieces several of them turn out to be built from, factored out
so that one definition serves all of them.

`mcp` is the five exchanges an MCP server answers, each one typed
and each one its own channel. It was once a tunneled HTTP exchange;
removing the tunnel lost nothing, because MCP over HTTP is JSON-RPC
with a transport under it and the transport was the only part
being carried - and it took with it every bug that came of
rebuilding a request rather than forwarding one. The image pull
went the same way later, into
`containers.oci`.

`filetree` is a live filesystem view - a container's filetree
channel answers with one, and so does the proxy's tree channel
that feeds it.

`listing` is a list stream's vocabulary and the list a consumer
keeps from it - every list of the civilization's and the provider's
tells the same changes, and is folded the same way.
`containers` is everything the three container scopes have in
common, which is everything but one exchange each: asking for a
container, working with its files, and the asks it makes back.

`description` is one short line of plain text: what an image
is described by.

`canonical` is the one form a value is hashed in - compact JSON
with every object key sorted at every depth - which every id that
is a hash is computed over.

`error` is the odd one out: a shape nothing carries yet. It is
here rather than beside whichever frame first needs it, because a
failure that means different things in different modules is a
failure every consumer has to learn twice.

The reason they live here rather than in whichever endpoint used
them first: a shape defined twice is two shapes that agree until
they do not, and the folds in
`Root.update` and
`Listing.push` are exactly the kind of
thing that would stop agreeing quietly."""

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
        platform as platform,
        relay as relay,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('base64', 'canonical', 'containers', 'description', 'error', 'filetree', 'listing', 'mcp', 'nullable', 'platform', 'relay', ))
