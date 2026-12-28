"""One identity, as a list answers it."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model

__all__ = ["Identity", "Source"]

Source = Literal["postgres", "filesystem", "missing"]
"""Where an identity is kept: in the civilization's database, in a file on
its host and not in its database, or in neither: `missing`, known by the tags
on it or by a record of a remote civilization that names it as our account
there."""


class Identity(Model):
    """One identity the civilization has, or knows of and is missing: its issuer, its
    subject, the tags the civilization keeps on it, and where it is kept. No
    token is ever answered."""

    issuer: str
    """The issuer, exactly as its tokens' `iss` names it."""
    subject: str
    """The subject: its tokens' `sub`."""
    tags: list[str]
    """The tags on it, as `tag` put them, sorted; none where it has
    none."""
    source: Source
    """Where it is kept."""
