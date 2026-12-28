"""Which agents the filter's `active` lets through."""

from __future__ import annotations

from typing import Literal

__all__ = ["Active", "History"]

History = Literal["ever", "never"]
"""The two words of `Active`: whether an agent has ever been active.
`"ever"`, active at some time; `"never"`, never active."""

Active = bool | History
"""The `active` member of the agents filter: now, or ever. Untagged on
the wire, a boolean or one of two words, the shapes never colliding.

- `True`: active now, a loop running in it; `False`: not active now.
- `"ever"`: active at some time (a container was started for it, which
  is what gives it a `last_active`, whether or not it is active now);
  `"never"`: never active, exactly the agents that have never run."""
