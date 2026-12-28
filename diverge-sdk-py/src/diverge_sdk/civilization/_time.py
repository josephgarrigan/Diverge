"""A `DateTime<Utc>` as chrono reads and writes it."""

from __future__ import annotations

from datetime import datetime, timezone
from typing import Annotated

from pydantic import AfterValidator, PlainSerializer

__all__ = ["UtcDateTime"]


def _utc(value: datetime) -> datetime:
    """The instant in UTC: a time with an offset is the same instant at
    `+00:00`, as chrono's `DateTime<Utc>` reads one; a time with none is
    taken as UTC."""
    if value.tzinfo is None:
        return value.replace(tzinfo=timezone.utc)
    return value.astimezone(timezone.utc)


def _written(value: datetime) -> str:
    """RFC 3339 as chrono writes a `DateTime<Utc>` (`SecondsFormat::AutoSi`,
    `Z`): no fraction for a whole second, else three digits where they
    say it all, else six."""
    value = _utc(value)
    base = value.strftime("%Y-%m-%dT%H:%M:%S")
    micro = value.microsecond
    if micro == 0:
        fraction = ""
    elif micro % 1000 == 0:
        fraction = f".{micro // 1000:03d}"
    else:
        fraction = f".{micro:06d}"
    return f"{base}{fraction}Z"


UtcDateTime = Annotated[datetime, AfterValidator(_utc), PlainSerializer(_written, return_type=str, when_used="json")]
"""A `chrono::DateTime<Utc>`: an aware `datetime` in UTC, written in JSON
as chrono writes it, `2026-09-21T15:04:05.123456Z`, `.123Z`, or no
fraction at all."""
