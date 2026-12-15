"""One tool, once and for all."""

from __future__ import annotations

from diverge_sdk._model import Model

from .owner import Owner

__all__ = ["Tool"]


class Tool(Model):
    """One tool, once and for all: the template it was made from, by id,
    and whose it is: the agent, itself once and for all, for a tool whose
    image's `scope` is `instance`; nobody in particular for one whose
    `scope` is `template`; another daemon for a tool that daemon runs.
    One JSON object: `{"template":...,"owner":...}`. See
    `reference.Tool`, the form a request names one by."""

    template: str
    """The tool template it was made from, by id: the hash of the
    template's canonical bytes."""
    owner: Owner
    """Whose it is: see `Owner`."""
