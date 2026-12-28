"""The actions that give an agent a tool, and take one from it."""

from __future__ import annotations

from typing import Literal

__all__ = ["Attach"]

Attach = Literal["attach", "detach"]
"""What a grant allows over a tool template and an agent together:
changing which tools the agent's record lists. Snake case on the wire:
`"attach"`, `"detach"`.

Each is what the endpoint of its name takes: `agents.attach` and
`agents.detach`.

- `attach`: List the template on the agent: the agent has the tool made from it.
- `detach`: Take the template off the agent's list."""
