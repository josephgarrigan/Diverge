"""A tool as a creator."""

from __future__ import annotations

from collections.abc import Callable, Mapping
from typing import Any, Self, TypeVar, cast

from pydantic import ModelWrapValidatorHandler, ValidationError, model_validator

from diverge_sdk._model import Model
from diverge_sdk.daemon.key.owner import Owner

__all__ = ["Tool"]

_T = TypeVar("_T")


class _DependencyTool(Model):
    """A 1.0.3 dependency tool, as a creator named one."""

    template: str
    """The template."""
    owner: Owner
    """The owner."""


class _Dependency(Model):
    """Rule 1."""

    dependency: _DependencyTool
    """The 1.0.3 dependency tool."""


class _RecordTool(Model):
    """A 1.0.3 tool on record, as a creator named one: its `index` and
    its `name` are members this reads past."""

    template: str
    """The template."""


class _Record(Model):
    """Rule 2."""

    record: _RecordTool
    """The 1.0.3 tool on record."""


def read(data: object, now: Callable[[object], _T]) -> _T:
    """Every shape a tool creator is read from: this daemon's, and the
    two of 1.0.3, tried in that order, as serde tries the variants of an
    untagged enum. `now` reads the shape this daemon writes; a 1.0.3
    shape is handed to it as that one, whatever sits beside it (a
    creator's `type`) kept."""
    try:
        return now(data)
    except ValidationError:
        if not isinstance(data, Mapping):
            raise
        members = cast(Mapping[str, Any], data)
        beside = {name: value for name, value in members.items() if name not in ("dependency", "record")}
        try:
            _Dependency.model_validate(members)
        except ValidationError:
            pass
        else:
            dependency = cast(Mapping[str, Any], members["dependency"])
            return now({**beside, "template": dependency["template"], "owner": dependency["owner"]})
        try:
            _Record.model_validate(members)
        except ValidationError:
            pass
        else:
            record = cast(Mapping[str, Any], members["record"])
            return now({**beside, "template": record["template"], "owner": "template"})
        raise


class Tool(Model):
    """A tool of the client's that made something, named once and for
    all by the template it was made from and whose it is: see
    `key.Tool`. Another daemon's tool makes nothing here, so the owner is
    never one. Its members sit beside the creator's own `type`:
    `{"type":"tool","template":...,"owner":...}`.

    # What a 1.0.3 daemon wrote

    A creator is kept wherever a thing's maker or a message's sender is:
    on records, and in every agent's log, which is read strictly and for
    good. A 1.0.3 daemon wrote a tool there in two shapes this one writes
    neither of, and both are read. The rules:

    1. **`{"dependency":{"template":...,"owner":...}}`** is the tool of
       that template and that owner: the same two members, one level
       down.
    2. **`{"record":{"template":...,"index":...,"name":...}}`** was a
       tool made by a request of its own, which had no owner. It is read
       as the tool of that template that is nobody's in particular, its
       index and its name let go: a tool that is no longer there, which a
       creator may always name.
    3. **Read, never written.** Either is written again as this type
       writes it, by whatever writes the record or sends the item on."""

    template: str
    """The tool template the tool was made from, by id."""
    owner: Owner
    """Whose the tool is: see `key.Owner`."""

    @model_validator(mode="wrap")
    @classmethod
    def _read(cls, data: Any, handler: ModelWrapValidatorHandler[Self]) -> Self:
        return read(data, handler)
