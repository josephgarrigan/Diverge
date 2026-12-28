"""The provider's one-answer exchanges, as their Rust performs them.

The answer that is the request's success comes back as its value, and
every other answer (a refusal the provider gave) is raised as the
endpoint's `ExecuteError`, beside the absence of an answer. Not a
barrel's: each endpoint's `execute` imports it by path and states its
own error kinds over it.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from typing import Any, Generic, TypeAlias, TypeVar

from diverge_sdk.civilization.client import one_shot
from diverge_sdk.civilization.client.error import OneShotError
from diverge_sdk.wire.client.handle import Handle
from diverge_sdk.wire.decode import Decode
from diverge_sdk.wire.encode import Encode

__all__ = ["ExecuteError", "Refused", "Settle", "Settled", "execute"]

Q = TypeVar("Q")
F = TypeVar("F")
T = TypeVar("T")


class ExecuteError(Exception):
    """A one-answer exchange that did not succeed: the machinery's
    kinds, a one-answer exchange's (`send`, `request`, `closed`,
    `frame`, `unanswered`, `misrouted`, `response`), or one of the
    endpoint's own refusals (`in_use`, `unsupported`, a `provider`
    carrying the provider's error, and the like), whose value
    is `refusal`."""

    kind: str
    """Which."""
    refusal: Any
    """What the refusal carried, where it carried anything."""

    def __init__(self, kind: str, refusal: Any = None) -> None:
        super().__init__(f"the exchange did not succeed: {kind}")
        self.kind = kind
        self.refusal = refusal


@dataclass(frozen=True, slots=True)
class Settled(Generic[T]):
    """An answer that is the success: its value."""

    value: T


@dataclass(frozen=True, slots=True)
class Refused:
    """An answer that is a refusal: its kind, and what it carried."""

    kind: str
    refusal: Any = None


Settle: TypeAlias = Callable[[F], Settled[T] | Refused]
"""How an answer settles: the success's value, or the refusal."""


async def execute(
    handle: Handle,
    request: Q,
    encode: Encode[Q],
    decode: Decode[F],
    settle: Callable[[F], Settled[T] | Refused],
) -> T:
    """Send `request`, read its one answer, and settle it: the value of a
    success, or the `ExecuteError` of a refusal or of no answer (the
    `OneShotError` its cause). There is no timeout: a provider that
    never answers is waited on until the connection ends."""
    try:
        frame = await one_shot.execute(handle, request, encode, decode)
    except OneShotError as error:
        raise ExecuteError(error.kind) from error
    settled = settle(frame)
    if isinstance(settled, Settled):
        return settled.value
    raise ExecuteError(settled.kind, settled.refusal)
