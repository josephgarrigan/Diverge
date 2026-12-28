"""What is done to identities the civilization has."""

from __future__ import annotations

from typing import Literal

__all__ = ["Over"]

Over = Literal["get", "list", "login", "delete"]
"""The actions over identities the civilization has, which a grant reaches as far as
its `within` says. Snake case on the wire: `"get"`, `"list"`, `"login"`,
`"delete"`.

- `get`: Get one, as `identities.get` does.
- `list`: List them, as `identities.list` does; the list sends what the grant reaches.
- `login`: Sign one in again, replacing it, as `identities.login` does for one already there.
- `delete`: Delete one, as `identities.delete` does."""
