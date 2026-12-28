"""A package's subpackages, loaded when first named.

Every barrel here hands its own children to `submodules`, so that
`import diverge_sdk` builds no model of any protocol, and naming
`diverge_sdk.civilization.endpoints.info` builds that module and what it
imports alone. Type checkers read the children from a `TYPE_CHECKING`
import beside the call: see this package's `CLAUDE.md`.
"""

from __future__ import annotations

import importlib
from collections.abc import Callable, Iterable, Mapping
from typing import Any

__all__ = ["submodules"]


def submodules(
    package: str,
    names: Iterable[str],
    flattened: Mapping[str, str] | None = None,
) -> tuple[Callable[[str], Any], Callable[[], list[str]]]:
    """The `__getattr__` and `__dir__` of the package named `package`,
    whose children are `names`: a child named is imported then, once,
    and any other name is the `AttributeError` Python raises for a
    module attribute that is not there.

    `flattened` names what the package re-exports from a child of its
    own without importing the child when the package loads: a name
    there, `{"Civilization": "civilization"}`, is read from that child the first
    time it is asked for. It is for a flattened file whose imports
    would close a cycle through the package itself; the package states
    the same names to a type checker with `from .child import *` under
    `TYPE_CHECKING`."""
    children = tuple(names)
    lazy = dict(flattened or {})
    module = importlib.import_module(package)

    def getattr_(name: str) -> Any:
        if name in children:
            child = importlib.import_module(f"{package}.{name}")
            setattr(module, name, child)
            return child
        if name in lazy:
            value = getattr(importlib.import_module(f"{package}.{lazy[name]}"), name)
            setattr(module, name, value)
            return value
        raise AttributeError(f"module {package!r} has no attribute {name!r}")

    def dir_() -> list[str]:
        return sorted(set(vars(module)) | set(children) | set(lazy))

    return getattr_, dir_
