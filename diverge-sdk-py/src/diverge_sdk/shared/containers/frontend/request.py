"""What opens a frontend request: its method, its path and its headers."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["PREFIX", "Head", "Request", "beneath", "reachable", "encode", "decode"]

PREFIX = "/frontend"
"""The prefix every reachable path begins with."""

_LOWER = str.maketrans("ABCDEFGHIJKLMNOPQRSTUVWXYZ", "abcdefghijklmnopqrstuvwxyz")


class Head(Model):
    """One HTTP request's head, as JSON: the method, the path with its
    query, and the headers in their order."""

    method: str
    """The method, as HTTP writes it: `GET`, `POST`, ...."""
    path: str
    """The path and the query, as the request line carries them:
    `/frontend/items?page=2`. See `reachable`."""
    headers: list[tuple[str, str]] = Field(default_factory=list[tuple[str, str]])
    """The headers, each a name and a value, in their order; a name may
    repeat. Always written; absent reads as none."""

    def reachable(self) -> bool:
        """Whether the path is one a frontend request may reach: one
        `beneath` `PREFIX`."""
        return beneath(self, PREFIX)

    def beneath(self, prefix: str) -> bool:
        """Whether the path is one beneath `prefix`: see `beneath`."""
        return beneath(self, prefix)


class Request(Model):
    """A frontend request as a run scope's channel carries it: the head,
    laid flat, and the write id the provider asks for the body by, as a
    write's content is asked for."""

    write_id: Annotated[int, Field(ge=0, le=0xFFFF_FFFF)]
    """The id the body is asked for by."""
    method: str
    """The head's method."""
    path: str
    """The head's path and query."""
    headers: list[tuple[str, str]] = Field(default_factory=list[tuple[str, str]])
    """The head's headers, in their order."""

    @property
    def head(self) -> Head:
        """The request's head."""
        return Head(method=self.method, path=self.path, headers=list(self.headers))


def beneath(head: Head, prefix: str) -> bool:
    """Whether the path is one beneath `prefix`, which is what a request
    through one of a program's doors may reach: `/frontend` for a
    frontend request, `/api` for an API request.

    The rules:

    1. It is `prefix` itself, or begins with `prefix` followed by `/` or
       `?`.
    2. No segment of it before the query is `.` or `..`.
    3. It holds no `\\`, and no `%2e`, `%2f` or `%5c`, in either case."""
    path = head.path
    # Rule 1.
    if not path.startswith(prefix):
        return False
    after = path[len(prefix) :]
    if not (after == "" or after.startswith("/") or after.startswith("?")):
        return False
    # Rule 3. ASCII lowercasing alone, as the Rust's.
    lower = path.translate(_LOWER)
    if "\\" in lower or "%2e" in lower or "%2f" in lower or "%5c" in lower:
        return False
    # Rule 2.
    before = path.split("?", 1)[0]
    return not any(segment in (".", "..") for segment in before.split("/"))


def reachable(head: Head) -> bool:
    """Whether the path is one a frontend request may reach: one
    `beneath` `PREFIX`."""
    return beneath(head, PREFIX)


def encode(head: Head) -> bytes:
    """The head's JSON, and nothing in front of it."""
    return json(head)


def decode(data: bytes) -> Head:
    """The head out of its JSON."""
    return value_of(Head, data)
