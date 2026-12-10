"""How far a dependency tool is shared."""

from __future__ import annotations

from typing import Literal

__all__ = ["Scope"]

Scope = Literal["instance", "template"]
"""What a dependency tool is one of: one per parent agent, or one per
dependency tool template, for every agent that declares it. A
`Tool`'s document states one, and no declaration says another. It is
read where the image is declared as a dependency, and not where it is
made into a standalone tool, which is one container of its own. An
agent's document has none.

The scope names the tool: the same declaration under the same scope
key is the same tool, joined and not made again. It does not name what
the tool's compartments are (those are of the same three scopes for
every container, see `container_proxy.inside.Scope`) but for one
thing: a template-scoped tool runs for no one agent, and so has no
`instance` compartment. Snake
case on the wire:

- `instance`: one tool per parent agent; the one scope under which a
  lazy tool mounts the agent's files.
- `template`: one tool per dependency tool template; every agent that
  declares that template is attached to the one tool."""
