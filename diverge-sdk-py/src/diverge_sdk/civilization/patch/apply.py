"""Applying a patch to a document."""

from __future__ import annotations

import copy
import re
from collections.abc import Sequence
from typing import Any, cast

from diverge_sdk.shared.error import JsonValue

from .error import Error, Kind
from .operation import Add, Copy, Move, Remove, Replace, Test

__all__ = ["apply", "writes"]

_Operation = Add | Remove | Replace | Move | Copy | Test


class _Failed(Exception):
    """One step's `Kind`, carried out of the step."""

    def __init__(self, kind: Kind) -> None:
        super().__init__(str(kind))
        self.kind = kind


def apply(document: JsonValue, patch: Sequence[_Operation]) -> JsonValue:
    """`document` with `patch` applied, operation by operation in order;
    the first operation that fails is the `Error` raised, and the
    document as it was is what the caller still holds: it is copied
    first, and nothing is written anywhere."""
    document = copy.deepcopy(document)
    for index, operation in enumerate(patch):
        try:
            document = _step(document, operation)
        except _Failed as failed:
            raise Error(index, operation.op, failed.kind) from None
    return document


def writes(patch: Sequence[_Operation], path: str) -> bool:
    """Whether the patch writes at `path` or beneath it: an `add`, a
    `remove`, a `replace` or the `path` of a `move` or a `copy` there, or
    the `from` of a `move` there, since a move takes away. A `test`
    writes nothing. What a civilization asks to know whether a member was
    touched, where touching it has an effect beyond its value."""

    def under(candidate: str) -> bool:
        return candidate == path or (candidate.startswith(path) and candidate[len(path) :].startswith("/"))

    for operation in patch:
        if isinstance(operation, Test):
            continue
        if isinstance(operation, Move) and under(operation.from_):
            return True
        if under(operation.path):
            return True
    return False


def _equal(left: Any, right: Any) -> bool:
    """JSON equality as serde_json's `Value` has it: a number is no
    boolean, and an integer is no float, so `1` is not `1.0`."""
    if isinstance(left, dict) and isinstance(right, dict):
        a = cast("dict[str, Any]", left)
        b = cast("dict[str, Any]", right)
        return a.keys() == b.keys() and all(_equal(a[key], b[key]) for key in a)
    if isinstance(left, list) and isinstance(right, list):
        x = cast("list[Any]", left)
        y = cast("list[Any]", right)
        return len(x) == len(y) and all(_equal(p, q) for p, q in zip(x, y))
    a = cast("object", left)
    b = cast("object", right)
    return type(a) is type(b) and a == b


def _step(document: Any, operation: _Operation) -> Any:
    """One operation applied."""
    if isinstance(operation, Add):
        return _add(document, _tokens(operation.path), operation.path, copy.deepcopy(operation.value))
    if isinstance(operation, Remove):
        _remove(document, _tokens(operation.path), operation.path)
        return document
    if isinstance(operation, Replace):
        tokens = _tokens(operation.path)
        value = copy.deepcopy(operation.value)
        if not tokens:
            return value
        parent = _get(document, tokens[:-1], operation.path)
        last = tokens[-1]
        if isinstance(parent, dict):
            members = cast("dict[str, Any]", parent)
            if last not in members:
                raise _Failed(Kind("missing", operation.path))
            members[last] = value
        elif isinstance(parent, list):
            items = cast("list[Any]", parent)
            items[_index(last, len(items), operation.path)] = value
        else:
            raise _Failed(Kind("container", operation.path))
        return document
    if isinstance(operation, Move):
        source = _tokens(operation.from_)
        target = _tokens(operation.path)
        if len(target) > len(source) and target[: len(source)] == source:
            raise _Failed(Kind("descendant", operation.path, operation.from_))
        value = _remove(document, source, operation.from_)
        return _add(document, target, operation.path, value)
    if isinstance(operation, Copy):
        value = copy.deepcopy(_get(document, _tokens(operation.from_), operation.from_))
        return _add(document, _tokens(operation.path), operation.path, value)
    if not _equal(_get(document, _tokens(operation.path), operation.path), operation.value):
        raise _Failed(Kind("test", operation.path))
    return document


def _tokens(path: str) -> list[str]:
    """The pointer's reference tokens, unescaped: none for the empty
    pointer, else one per `/`-led part."""
    if path == "":
        return []
    if not path.startswith("/"):
        raise _Failed(Kind("pointer", path))
    return [_unescape(token, path) for token in path[1:].split("/")]


def _unescape(token: str, path: str) -> str:
    """One token with `~1` read as `/` and `~0` as `~`, any other `~`
    the pointer's refusal."""
    if re.search(r"~(?![01])", token):
        raise _Failed(Kind("pointer", path))
    return token.replace("~1", "/").replace("~0", "~")


def _index(token: str, length: int, path: str) -> int:
    """The index a token names in a list of `length`, for a place that
    exists; `-` is none."""
    if not re.fullmatch(r"0|[1-9][0-9]*", token):
        raise _Failed(Kind("index", path))
    index = int(token)
    if index >= length:
        raise _Failed(Kind("index", path))
    return index


def _get(document: Any, tokens: list[str], path: str) -> Any:
    """What is at the tokens."""
    at = document
    for token in tokens:
        if isinstance(at, dict):
            members = cast("dict[str, Any]", at)
            if token not in members:
                raise _Failed(Kind("missing", path))
            at = members[token]
        elif isinstance(at, list):
            items = cast("list[Any]", at)
            at = items[_index(token, len(items), path)]
        else:
            raise _Failed(Kind("container", path))
    return at


def _add(document: Any, tokens: list[str], path: str, value: Any) -> Any:
    """`value` put at the tokens: the whole document for none; else into
    the parent, which must exist and be an object or a list."""
    if not tokens:
        return value
    parent = _get(document, tokens[:-1], path)
    last = tokens[-1]
    if isinstance(parent, dict):
        cast("dict[str, Any]", parent)[last] = value
    elif isinstance(parent, list):
        items = cast("list[Any]", parent)
        if last == "-":
            items.append(value)
        else:
            # One past the end is a place for an add, and `_index`
            # refuses it: the end is asked for separately.
            at = len(items) if last == str(len(items)) else _index(last, len(items), path)
            items.insert(at, value)
    else:
        raise _Failed(Kind("container", path))
    return document


def _remove(document: Any, tokens: list[str], path: str) -> Any:
    """What was at the tokens, taken away; the whole document is
    nobody's to take."""
    if not tokens:
        raise _Failed(Kind("root"))
    parent = _get(document, tokens[:-1], path)
    last = tokens[-1]
    if isinstance(parent, dict):
        members = cast("dict[str, Any]", parent)
        if last not in members:
            raise _Failed(Kind("missing", path))
        return members.pop(last)
    if isinstance(parent, list):
        items = cast("list[Any]", parent)
        return items.pop(_index(last, len(items), path))
    raise _Failed(Kind("container", path))
