"""One part of a link, written and read: rule 5 of `link`."""

from __future__ import annotations

import re

from .error import LinkError

__all__ = ["write", "read", "index"]


def _unreserved(byte: int) -> bool:
    """Whether the byte is written as itself."""
    return (0x30 <= byte <= 0x39) or (0x41 <= byte <= 0x5A) or (0x61 <= byte <= 0x7A) or byte in b"-._~"


def write(part: str) -> str:
    """The part, percent-encoded."""
    return "".join(chr(byte) if _unreserved(byte) else f"%{byte:02X}" for byte in part.encode("utf-8"))


def read(written: str) -> str:
    """The part a written one is: never empty, every byte unreserved or
    one of a `%` and two hexadecimal digits, and UTF-8 once read; else
    the `part` `LinkError`."""
    data = written.encode("utf-8")
    out = bytearray()
    at = 0
    while at < len(data):
        byte = data[at]
        if _unreserved(byte):
            out.append(byte)
            at += 1
            continue
        digits = data[at + 1 : at + 3]
        if byte != 0x25 or not re.fullmatch(rb"[0-9A-Fa-f]{2}", digits):
            raise LinkError("part", written)
        out.append(int(digits, 16))
        at += 3
    if not out:
        raise LinkError("part", written)
    try:
        return out.decode("utf-8")
    except UnicodeDecodeError:
        raise LinkError("part", written) from None


def index(written: str) -> int:
    """The index a written one is: decimal digits alone, with no leading
    zero but for `0` itself, and within 64 bits; else the `index`
    `LinkError`."""
    if not re.fullmatch(r"0|[1-9][0-9]*", written, flags=re.ASCII):
        raise LinkError("index", written)
    value = int(written)
    if value >> 64:
        raise LinkError("index", written)
    return value
