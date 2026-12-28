"""Which of a tool program's two doors is exposed."""

from __future__ import annotations

from typing import Literal

__all__ = ["Door"]

Door = Literal["frontend", "api"]
"""One of a tool program's two doors. Snake case on the wire:
`"frontend"`, its frontend beneath `/frontend`; `"api"`, its API
beneath `/api`."""
