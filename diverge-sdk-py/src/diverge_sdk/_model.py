"""The base every model of this package is made from.

A model states the JSON form of a Rust type, as serde writes it: the
members in the Rust's order, under their wire names, and absent where
serde skips them. `Model` ignores members it does not know, as serde
does by default; `Strict` refuses them, as `deny_unknown_fields` does.
"""

from __future__ import annotations

from typing import Any

from pydantic import BaseModel, ConfigDict

__all__ = ["Model", "Strict", "is_none", "is_empty", "by_key"]

class Model(BaseModel):
    """A struct whose unknown members are ignored."""

    model_config = ConfigDict(
        serialize_by_alias=True,
        validate_by_name=True,
        validate_by_alias=True,
        ser_json_bytes="base64",
        val_json_bytes="base64",
        extra="ignore",
    )


class Strict(BaseModel):
    """A struct whose unknown members are refused: `deny_unknown_fields`."""

    model_config = ConfigDict(
        serialize_by_alias=True,
        validate_by_name=True,
        validate_by_alias=True,
        ser_json_bytes="base64",
        val_json_bytes="base64",
        extra="forbid",
    )


def is_none(value: Any) -> bool:
    """`skip_serializing_if = "Option::is_none"`: for `Field(exclude_if=...)`."""
    return value is None


def is_empty(value: Any) -> bool:
    """`skip_serializing_if = "Vec::is_empty"` (or a map's): for `Field(exclude_if=...)`."""
    return value is not None and len(value) == 0


def by_key(value: dict[str, Any]) -> dict[str, Any]:
    """A `BTreeMap`'s order: the map with its keys sorted, as serde writes
    one. For `AfterValidator(by_key)`, so a map made in any order is
    written in the one."""
    return {key: value[key] for key in sorted(value)}
