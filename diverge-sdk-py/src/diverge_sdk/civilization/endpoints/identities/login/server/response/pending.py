"""What a person needs to approve a login."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model, is_none

__all__ = ["Pending"]


class Pending(Model):
    """What a person needs to approve a login, as the issuer's device
    authorization answer gives it: never the device code."""

    user_code: str
    """The code the person enters."""
    verification_uri: str
    """Where the person enters it."""
    verification_uri_complete: str | None = Field(default=None, exclude_if=is_none)
    """Where the person need not enter it: the URI with the code in it,
    where the issuer gives one."""
    expires_in: Annotated[int, Field(ge=0, le=0xFFFF_FFFF_FFFF_FFFF)]
    """The seconds the code is good for."""
