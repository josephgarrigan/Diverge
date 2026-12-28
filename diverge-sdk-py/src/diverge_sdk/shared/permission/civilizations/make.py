"""What records a remote civilization."""

from __future__ import annotations

from typing import Literal

__all__ = ["Make"]

Make = Literal["add"]
"""The actions over remote civilizations that make a record where there was none.
Snake case on the wire: `"add"`.

- `add`: Record a remote civilization, as `civilizations.add` does."""
