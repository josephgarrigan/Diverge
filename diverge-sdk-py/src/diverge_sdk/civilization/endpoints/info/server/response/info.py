"""What the civilization says it is."""

from __future__ import annotations

from diverge_sdk._model import Model

__all__ = ["Info"]


class Info(Model):
    """What the civilization says it is: its version."""

    version: str
    """The civilization's version, `MAJOR.MINOR.PATCH`, as its manifest says
    it: the version of the civilization, the provider and the SDKs together,
    and so the revision of the protocol it speaks."""
