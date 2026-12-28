"""The prefix a tool's MCP tools are merged under."""

from __future__ import annotations

__all__ = ["SEPARATOR", "fold", "exposed", "split"]

SEPARATOR = "_"
"""The separator between a prefix and the name the tool itself knows:
the one character a prefix never holds."""


def fold(name: str) -> str | None:
    """A tool server's own name (its `serverInfo.name`, as it answered
    `server/discover` or `initialize`) folded to the prefix its tools are
    merged under in an agent's list; `None` for a name with nothing left,
    which names no tool. Its resources are merged as the server gave
    them, under no prefix, and no prompt is merged.

    The rules:

    1. **Lowercase.** Every ASCII letter is made lowercase.
    2. **`[a-z0-9]` is kept; anything else is `-`.** The `SEPARATOR`
       among them, so a prefix never holds it and an exposed name splits
       at its first.
    3. **A run of `-` is one, and none leads or trails.**
    4. **Nothing left is no prefix.** There is no name stood in for it: a
       server that names itself by nothing a prefix keeps is refused
       where its name is first read.

    Two tools whose names fold alike are told apart by the caller that
    merges them: the first keeps the prefix, and each one after takes
    `<prefix>-2`, `<prefix>-3`, in the order they were given to the
    agent."""
    folded: list[str] = []
    dash = True
    for character in name:
        # An ASCII letter made lowercase; every other character as it is.
        lower = character.lower() if "A" <= character <= "Z" else character
        if "a" <= lower <= "z" or "0" <= lower <= "9":
            folded.append(lower)
            dash = False
        elif not dash:
            folded.append("-")
            dash = True
    kept = "".join(folded).rstrip("-")
    return kept if kept else None


def exposed(prefix: str, name: str) -> str:
    """The exposed name of a tool's MCP tool: `<prefix>_<name>`."""
    return f"{prefix}{SEPARATOR}{name}"


def split(exposed: str) -> tuple[str, str] | None:
    """An exposed name split at its first separator: the prefix, and the
    name the tool itself knows. `None` for a name with no separator."""
    prefix, separator, name = exposed.partition(SEPARATOR)
    return (prefix, name) if separator else None
