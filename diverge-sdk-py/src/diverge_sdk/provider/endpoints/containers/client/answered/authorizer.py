"""Whether a request is authorized, answered."""

from __future__ import annotations

from typing import Literal

from diverge_sdk.shared import error as shared_error
from diverge_sdk.shared.containers.authorizer.response import frame
from diverge_sdk.shared.containers.authorizer.response.answer import Answer

from .answered import Item, Refusal

__all__ = ["Authorizer"]


def Authorizer(payload: bytes) -> Item[Answer] | Refusal[shared_error.Error] | Literal["too_large"]:
    """The program's answer, once; or why it gave none."""
    answer = frame.decode(payload)
    if answer == "too_large":
        return "too_large"
    if isinstance(answer, frame.AnswerVariant):
        return Item(answer.answer)
    return Refusal(answer.error)
