"""What a server's channel request frame carries on an expose run
scope."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model
from diverge_sdk.shared.containers.frontend.request import Head
from diverge_sdk.wire.decode import value_of
from diverge_sdk.wire.encode import json

__all__ = ["Frame", "encode", "decode"]


class Frame(Model):
    """A request arrived at the exposure: the provider's half of it.

    One JSON object: the `request_id`, then the head's own members
    (`method`, `path`, `headers`) as `Head` states them, laid flat:

    `{"request_id":7,"method":"GET","path":"/items?page=2","headers":[["accept","*/*"]]}`

    What arrives on the channel is the connector's answer (the response,
    as `frontend.output` frames) and the connector finishing the channel
    is the response whole; a finish that no `Head` precedes is the
    connector declining. The connector's own half is a channel it opens,
    quoting the id this carries.

    A struct, and no tag: one thing to ask is a struct, and a tag byte
    would be a discriminant with nothing to discriminate."""

    request_id: int = Field(ge=0, le=0xFFFFFFFF)
    """The request, by an id unique among the requests of the scope that
    are not over: what the connector's half quotes."""
    method: str
    """The head's method."""
    path: str
    """The head's path: what follows the exposure's path in the URL,
    query included. It begins with `/`, and is `/` alone where nothing
    follows."""
    headers: list[tuple[str, str]] = Field(default_factory=list[tuple[str, str]])
    """The head's headers, in their order. No header of it is named
    `diverge.network`."""

    @property
    def head(self) -> Head:
        """The request's head (the flattened members), as `Head`."""
        return Head(method=self.method, path=self.path, headers=list(self.headers))


def encode(frame: Frame) -> bytes:
    """The frame as JSON, and nothing in front of it."""
    return json(frame)


def decode(data: bytes) -> Frame:
    """The frame out of its JSON."""
    return value_of(Frame, data)
