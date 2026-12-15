"""What is done to agent templates that exist."""

from __future__ import annotations

from typing import Literal

__all__ = ["Over"]

Over = Literal["get", "arguments", "delete", "list"]
"""The actions over agent templates that exist, which a grant reaches as
far as its `within` says. Snake case on the wire: `"get"`,
`"arguments"`, `"delete"`, `"list"`.

- `get`: Get one, as `agents.templates.get` does.
- `arguments`: See one's arguments: have a `get` or a `list` whose request says `"arguments": true` answered with them. Held beside `get` or `list` and never in place of either: alone it answers nothing.
- `delete`: Delete one, as `agents.templates.delete` does.
- `list`: List them, as `agents.templates.list` does; the list sends what the grant reaches."""
