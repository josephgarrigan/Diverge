"""What is done to tool templates that exist."""

from __future__ import annotations

from typing import Literal

__all__ = ["Over"]

Over = Literal["get", "arguments", "delete", "list"]
"""The actions over tool templates that exist, which a grant reaches as far
as its `within` says. Snake case on the wire: `"get"`, `"arguments"`,
`"delete"`, `"list"`.

- `get`: Get one, as `tools.templates.get` does.
- `arguments`: See one's arguments: have a `get` or a `list` whose request says `"arguments": true` answered with them. It is held beside `get` or `list` and never in place of either: alone it answers nothing.
- `delete`: Delete one, as `tools.templates.delete` does.
- `list`: List them, as `tools.templates.list` does; the list sends what the grant reaches."""
