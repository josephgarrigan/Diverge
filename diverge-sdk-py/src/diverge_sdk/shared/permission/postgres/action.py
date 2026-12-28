"""What is done with the database."""

from __future__ import annotations

from typing import Literal

__all__ = ["Action"]

Action = Literal["get", "list"]
"""The actions over the database, each the endpoint of the same name under
`postgres`. Snake case on the wire: `"get"`, `"list"`.

- `get`: Read which database the civilization serves, a remote URL without its password.
- `list`: List the container connections open through it."""
