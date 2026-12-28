"""Containers: one substrate, and the two things a caller does with it.

A provider runs a container for a caller (an image, limits, arguments) and the
caller then works with what runs inside. Two families, told apart by what that
is:

- `agents`: a conversation. The agent's chunks ride the scope's own main
  stream after the id; an `enqueue` channel sends it a message, starting
  a loop when none runs and queueing one when it does.
- `tools`: an MCP server. The caller opens the five MCP exchanges into
  it.

What a container of an image takes is no scope here: an image's
DIVERGE.md is read on the image's own scope, `images.read`.

Everything else is identical, and it is most of the wire: the request
that makes a container carries its arguments (a JSON value the image
defines, fixed for the container's life); each family has a `run` that
owns the container's life; every scope reads and writes files, watches
the tree, and relays what the container asks of the caller: its database
connections, its civilization connection, its tool calls outward. All of that
is defined once, in `shared.containers`, and each scope's frames wrap or
alias it. The two runs' channel tags are laid out so the shared part
comes first and identically, and the family's own exchange takes the
tags after it.

# The main stream is the id, and then the agent

A run answers with the container's `shared.containers.response.Id`,
which says where its image came from (the caller's Store, a registry, or
the caller) or with a refusal, among them `proof_failed`: the caller
supplied the image and did not prove it holds it. An agent container's
stream then carries the agent's chunks for as long as the container
runs; a tool container's carries nothing more than the proxy's word of
its activity. An error ends the scope. Everything else a caller reads (a
filetree, a file) is a channel the caller opens, so a caller that wants
none of it pays for none of it.

# Why one family is not enough

An agent and a tool server are both a container, and the wire treats
them as one until the caller reaches in. They are two families rather
than one with a flag because the reaching in is typed (a loop's request
and its chunks, an MCP exchange and its result) and a single
channel-request enum carrying both would carry variants that can never
be valid on half the scopes it serves.

# And a way to use them

Each scope's `client.execute` performs the exchange rather than
describing it: hand it a `wire.client.handle.Handle`, the request and,
for a run, the caller's `provider.client.Answerers`, and get back the
container's id and a handle that holds the scope for the container's
life, opens every channel the caller may open, and answers every channel
the provider opens. What the two share is `client`, written once."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        agents as agents,
        client as client,
        tools as tools,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("agents", "client", "tools"))
