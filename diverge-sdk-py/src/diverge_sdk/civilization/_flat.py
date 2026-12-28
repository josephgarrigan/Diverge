"""A model with one member flattened: `#[serde(flatten)]`."""

from __future__ import annotations

from typing import Any, ClassVar

from pydantic import BaseModel, SerializerFunctionWrapHandler, model_serializer, model_validator

from diverge_sdk._model import Model

__all__ = ["Flat"]


class Flat(Model):
    """A model one of whose members, named by `flattened`, is
    `#[serde(flatten)]`: its own members lie among the parent's, at its
    place, as serde writes them. The rules, serde's:

    1. **Read**: every member of the object that is none of the parent's
       other members is the flattened member's, gathered into one object
       and validated as its type (a model, or a union of them).
    2. **Written**: the flattened member's own members are spread in its
       place, between the parent's members before and after it."""

    flattened: ClassVar[str] = "type"
    """The name of the flattened member."""

    @model_validator(mode="before")
    @classmethod
    def _gather(cls, data: Any) -> Any:
        """Rule 1."""
        if not isinstance(data, dict):
            return data
        given: dict[str, Any] = dict(data)  # pyright: ignore[reportUnknownArgumentType]
        if isinstance(given.get(cls.flattened), (BaseModel, dict)):
            # Built in code, the member given whole: nothing to gather.
            return given
        own = {field.alias or name for name, field in cls.model_fields.items() if name != cls.flattened}
        own |= {name for name in cls.model_fields if name != cls.flattened}
        kept = {name: value for name, value in given.items() if name in own}
        kept[cls.flattened] = {name: value for name, value in given.items() if name not in own}
        return kept

    @model_serializer(mode="wrap")
    def _spread(self, handler: SerializerFunctionWrapHandler) -> dict[str, Any]:
        """Rule 2."""
        written: dict[str, Any] = handler(self)
        field = type(self).model_fields[type(self).flattened]
        key = field.alias or type(self).flattened
        out: dict[str, Any] = {}
        for name, value in written.items():
            if name == key and isinstance(value, dict):
                out.update(value)  # pyright: ignore[reportUnknownArgumentType]
            else:
                out[name] = value
        return out
