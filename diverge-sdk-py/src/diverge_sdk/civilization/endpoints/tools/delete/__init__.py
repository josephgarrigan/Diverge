"""Deleting a tool.

One request, one answer. A client names a tool of its own, by its
template and its owner; the civilization answers that the tool is
deleted, that no tool is the one named, that something has it or names
it, or that it failed, and the scope finishes. The rules:

1. **The one way a tool goes**, but its owner's delete: a tool an
   agent owns goes with the agent, as `agents.delete` states, and so
   may a tool template that names it, with its tools. A tool nothing
   has is kept until it is deleted.
2. **Refused while an agent has it**, by its template or attached, the
   agent's container up or not, and **while an account or a template names
   it** its authorizer: the answer is `in_use`, naming them all, and
   nothing changed.
3. **All of the tool's own goes**: its container, stopped if it was
   up, whatever was being done in it; its record and its tags; its
   `instance` compartment of the database, with every table in it;
   its log, every watch on it ended; and every event it is a party to.
4. **The template stays**, with its `template` compartment, and its
   image's: they are every tool's of the template, and of the image.
   An agent that comes to have the template's tool after has a new
   one, with nothing of this one's.

Split by who SENDS, as everywhere else: the question is in `client`, the
answer in `server`."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        client as client,
        server as server,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ('client', 'server', ))
