"""Why a string is no link."""

from __future__ import annotations

from typing import Literal

__all__ = ["LinkError", "LinkErrorKind"]

LinkErrorKind = Literal["scheme", "family", "parts", "part", "index", "tab", "no_such_tab"]
"""Which rule of `link` a string does not keep."""


class LinkError(ValueError):
    """Why a string is no `Link`, by the rule of `link` it does not
    keep: `scheme` (rule 1), `family` and `parts` (rule 3), `part` and
    `index` (rule 5), `tab` and `no_such_tab` (rule 4)."""

    kind: LinkErrorKind
    """Which."""
    value: str | None
    """What was refused: the family, the part, the index or the tab;
    for `no_such_tab`, the family. `None` for `scheme`."""
    tab: str | None
    """For `no_such_tab`, the tab."""

    def __init__(self, kind: LinkErrorKind, value: str | None = None, tab: str | None = None) -> None:
        messages = {
            "scheme": "a link begins with `diverge://`",
            "family": f"`{value}` is no family a link names",
            "parts": f"a link to `{value}` does not have these parts",
            "part": f"`{value}` is not a part of a link as one is written",
            "index": f"`{value}` is not an index",
            "tab": f"`{value}` is no tab",
            "no_such_tab": f"nothing of `{value}` has a `{tab}` tab",
        }
        super().__init__(messages[kind])
        self.kind = kind
        self.value = value
        self.tab = tab
