"""A request's name."""

from __future__ import annotations

__all__ = ["RequestId"]

RequestId = str
"""What a request is known by, from its creation to its end: a string the
civilization draws at random when the request is created, and which nothing
else is read from. A listener answers a request by it, and is told of
a withdrawal by it."""
