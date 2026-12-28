"""The tab a link opens."""

from __future__ import annotations

from typing import Literal

__all__ = ["Tab", "ALL", "named"]

Tab = Literal["logs", "filesystem", "console", "frontend"]
"""One tab of a thing, rule 4 of `link`, by the word a link writes for
it: `logs`, its log; `filesystem`, its container's files; `console`, a
shell in its container; `frontend`, its frontend."""

ALL: tuple[Tab, ...] = ("logs", "filesystem", "console", "frontend")
"""Every tab, in the order a client shows them. The Rust's `Tab::ALL`."""


def named(name: str) -> Tab | None:
    """The tab a word names, or `None` for a word that is none of the
    four. The Rust's `Tab::named`; a tab's `name` is the word itself."""
    for tab in ALL:
        if tab == name:
            return tab
    return None
