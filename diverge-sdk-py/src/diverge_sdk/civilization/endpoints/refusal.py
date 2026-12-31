"""A request refused in its own words, whichever request it is."""

from __future__ import annotations

import importlib
from typing import Any

from diverge_sdk.shared import error as shared_error

from .client_request import ClientRequest, _BY_KIND  # pyright: ignore[reportPrivateUsage]

__all__: list[str] = []


def _response(request: ClientRequest) -> Any:
    """The `server.response` module of the request's endpoint."""
    return importlib.import_module(_BY_KIND[request.kind].module + ".server.response")


def unauthorized(request: ClientRequest) -> bytes | None:
    """The request's own `unauthorized` answer, encoded; `None` for an
    invalid request, or a frame that cannot be written. The Rust's
    `ClientRequest::unauthorized`."""
    if request.kind == "invalid":
        return None
    response = _response(request)
    try:
        encoded: bytes = response.encode("unauthorized")
    except Exception:  # noqa: BLE001 - a frame that cannot be written is none
        return None
    return encoded


def unauthorized_with_error(request: ClientRequest, error: shared_error.Error) -> bytes | None:
    """The request's own `unauthorized_with_error` answer, encoded,
    carrying `error`, why the authorizer gave no answer; `None` for an
    invalid request, or a frame that cannot be written. The Rust's
    `ClientRequest::unauthorized_with_error`."""
    if request.kind == "invalid":
        return None
    response = _response(request)
    try:
        encoded: bytes = response.encode(response.UnauthorizedWithError(unauthorized_with_error=error))
    except Exception:  # noqa: BLE001 - a frame that cannot be written is none
        return None
    return encoded


def unauthorized_with_message(request: ClientRequest, message: str) -> bytes | None:
    """The request's own `unauthorized_with_message` answer, encoded,
    carrying `message`, what the authorizer said with its refusal; `None`
    for an invalid request, or a frame that cannot be written. The Rust's
    `ClientRequest::unauthorized_with_message`."""
    if request.kind == "invalid":
        return None
    response = _response(request)
    try:
        encoded: bytes = response.encode(response.UnauthorizedWithMessage(unauthorized_with_message=message))
    except Exception:  # noqa: BLE001 - a frame that cannot be written is none
        return None
    return encoded


def error(request: ClientRequest, error: shared_error.Error) -> bytes | None:
    """The request's own `error` answer, encoded, carrying `error`;
    `None` for an invalid request, or a frame that cannot be written.
    The Rust's `ClientRequest::error`."""
    if request.kind == "invalid":
        return None
    response = _response(request)
    try:
        encoded: bytes = response.encode(response.ErrorVariant(error=error))
    except Exception:  # noqa: BLE001 - a frame that cannot be written is none
        return None
    return encoded
