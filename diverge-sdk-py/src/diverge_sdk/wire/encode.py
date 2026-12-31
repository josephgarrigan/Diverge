"""How a type becomes a payload's bytes.

A payload is never sent alone: it goes out behind a nine-byte header,
and what an endpoint's `encode` hands back is the payload alone. Nearly
every payload is one tag byte and then JSON, which is what these
helpers write; postcard has its own module.
"""

from __future__ import annotations

import json as _json
import math
from collections.abc import Callable
from decimal import Decimal
from typing import Any, TypeAlias, TypeVar

from pydantic import BaseModel, TypeAdapter

from diverge_sdk import MAX_VALUE_SIZE

__all__ = ["Encode", "json", "json_fits", "json_size", "serde_float", "write_value", "tagged", "utf8", "Writer"]

T = TypeVar("T")

Encode: TypeAlias = Callable[[T], bytes]
"""An encoder: a value to the payload bytes that carry it. The Rust's
`Encode` trait, as the function beside each type that implements it:
by value, since a payload is bytes and Python has no borrow to save."""


def utf8(text: str) -> bytes:
    """`text` as UTF-8."""
    return text.encode("utf-8")


def serde_float(value: float) -> str:
    """A float as serde_json writes it: the shortest digits that read
    back as the same float, laid out as the `ryu` crate lays them out
    (`1e16`, `0.00001`, `1.0`), and `null` for one that is not
    finite."""
    if not math.isfinite(value):
        return "null"
    if value == 0:
        return "-0.0" if math.copysign(1.0, value) < 0 else "0.0"
    parts = Decimal(repr(value)).as_tuple()
    sign = parts.sign
    exponent = parts.exponent
    digit_tuple: tuple[int, ...] = parts.digits
    written = "".join(str(digit) for digit in digit_tuple).lstrip("0")
    digits = written.rstrip("0")
    k = int(exponent) + len(written) - len(digits)
    length = len(digits)
    kk = length + k
    out = "-" if sign else ""
    if 0 <= k and kk <= 16:
        out += digits + "0" * k + ".0"
    elif 0 < kk <= 16:
        out += digits[:kk] + "." + digits[kk:]
    elif -5 < kk <= 0:
        out += "0." + "0" * (-kk) + digits
    elif length == 1:
        out += f"{digits}e{kk - 1}"
    else:
        out += f"{digits[0]}.{digits[1:]}e{kk - 1}"
    return out



def write_value(value: Any, out: list[str]) -> None:
    """`value`, a plain JSON value (dicts, lists, strings, numbers,
    booleans, `None`), appended to `out` as compact JSON exactly as
    serde_json writes it: no space after a separator, nothing escaped
    that need not be, and floats laid out as `serde_float` lays them."""
    if value is None:
        out.append("null")
    elif value is True:
        out.append("true")
    elif value is False:
        out.append("false")
    elif isinstance(value, int):
        out.append(str(value))
    elif isinstance(value, float):
        out.append(serde_float(value))
    elif isinstance(value, str):
        out.append(_json.dumps(value, ensure_ascii=False))
    elif isinstance(value, dict):
        out.append("{")
        for index, (key, item) in enumerate(value.items()):  # type: ignore[union-attr]
            if index:
                out.append(",")
            out.append(_json.dumps(key, ensure_ascii=False))
            out.append(":")
            write_value(item, out)
        out.append("}")
    elif isinstance(value, (list, tuple)):
        out.append("[")
        for index, item in enumerate(value):  # type: ignore[arg-type]
            if index:
                out.append(",")
            write_value(item, out)
        out.append("]")
    else:
        raise TypeError(f"not a JSON value: {type(value).__name__}")


def json(value: Any, adapter: TypeAdapter[Any] | None = None) -> bytes:
    """`value` as compact JSON in UTF-8: byte for byte what serde_json
    writes for the same value. A model is taken in its JSON form by its
    own serializer (wire names, skipped members left out); a union is
    taken by the `adapter` that states it; anything else is a JSON
    value as it is. Floats are written as serde_json writes them
    (`1e16`, `2.0`), which pydantic's own writer does not."""
    if adapter is not None:
        plain = adapter.dump_python(value, mode="json", by_alias=True)
    elif isinstance(value, BaseModel):
        plain = value.model_dump(mode="json", by_alias=True)
    else:
        plain = value
    out: list[str] = []
    write_value(plain, out)
    return "".join(out).encode("utf-8")


def json_size(value: Any, adapter: TypeAdapter[Any] | None = None) -> int:
    """How many bytes `value` is as JSON: what is to be kept under
    `MAX_VALUE_SIZE` is measured as it is written, which may be longer
    than what it was read from."""
    return len(json(value, adapter))


def json_fits(value: Any, adapter: TypeAdapter[Any] | None = None) -> bool:
    """Whether `value` is, as JSON, no more than one value may be."""
    return json_size(value, adapter) <= MAX_VALUE_SIZE


def tagged(tag: int, body: bytes | None = None) -> bytes:
    """One tag byte, then `body`, or the tag alone for a variant that
    carries nothing: the shape of every tagged payload on the wire."""
    if not 0 <= tag <= 0xFF:
        raise ValueError(f"a tag is one byte, and {tag} is not")
    return bytes((tag,)) if body is None else bytes((tag,)) + body


class Writer:
    """Where a payload writes itself: a buffer that can only be
    APPENDED to. A frame's header is written first and its payload
    appended behind it, and nothing on this surface can reach a byte
    that was already there."""

    __slots__ = ("_buffer",)

    def __init__(self, capacity: int = 64) -> None:
        del capacity
        self._buffer = bytearray()

    def extend_from_slice(self, data: bytes) -> None:
        """Append bytes."""
        self._buffer += data

    def reserve(self, additional: int) -> None:
        """Reserve room for `additional` more bytes. A Python buffer
        grows by itself; this exists so the Rust's callers read the
        same here."""
        del additional

    def len(self) -> int:
        """How many bytes this writer has appended."""
        return len(self._buffer)

    def is_empty(self) -> bool:
        """Whether nothing has been appended yet."""
        return not self._buffer

    def bytes(self) -> bytes:
        """What was written, copied out."""
        return bytes(self._buffer)
