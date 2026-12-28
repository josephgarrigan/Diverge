"""The refusal the handlers answer on their own, without asking the
manager: a digest the caller owns no image by."""

from __future__ import annotations

from diverge_sdk.shared.error import Error

__all__ = ["unknown"]


def unknown(digest: str) -> Error:
    """The error for a digest the caller owns no image by: the manager
    answered none.

    `{"kind":"image","error":"no image `sha256:...` in the Store"}`"""
    return {"kind": "image", "error": f"no image `{digest}` in the Store"}


