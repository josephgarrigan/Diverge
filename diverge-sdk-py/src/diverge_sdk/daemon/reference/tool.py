"""One tool, named by its template and whose it is."""

from __future__ import annotations

from diverge_sdk._model import Strict

from .owner import Owner

__all__ = ["Tool"]


class Tool(Strict):
    """One tool: its template, by id, and whose it is (the one agent,
    nobody in particular, or another daemon: see `Owner`). The pair names
    the tool, which the `tools` list reports one item for: a template
    that is none, and an owner the template has no tool under, are each
    the request's `not_found`. One JSON object:
    `{"template":...,"owner":...}`.

    A tool has no name of its own and no index: nothing makes one but an
    agent's declaring or listing its template, and its template and its
    owner are all there is to tell it by."""

    template: str
    """The tool template, by id: the hash of its canonical bytes, as the
    `tools` list reports it."""
    owner: Owner
    """Whose the tool is: see `Owner`."""
