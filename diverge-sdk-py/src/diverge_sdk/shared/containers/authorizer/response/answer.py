"""The program's answer."""

from __future__ import annotations

from pydantic import Field, StrictBool

from diverge_sdk._model import Model, is_none

__all__ = ["Answer"]


class Answer(Model):
    """What the program says: `{"authorized":true}`,
    `{"authorized":false}`, or `{"authorized":false,"message":"..."}`. The
    body of its `2xx`."""

    authorized: StrictBool
    """Whether the request may be served."""
    message: str | None = Field(default=None, exclude_if=is_none)
    """What the requester is told with a refusal: what it may do instead,
    say. Read only where `authorized` is `false`."""
