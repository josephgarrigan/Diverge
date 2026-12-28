"""What a client's channel request frame carries for an agent container
begin."""

from __future__ import annotations

from typing import Annotated

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_request
from diverge_sdk.shared.containers.enqueue.request import request as enqueue_request
from diverge_sdk.shared.containers.postgres.request import postgres as postgres_request
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = ["Frame", "FRAME", "Postgres", "Enqueue", "Civilization", "encode", "decode"]


class Postgres(Strict):
    """The server's half of a database connection. Tag `0`.

    Opened once the server has taken the proxy's half, quoting the same
    connection; what comes back is everything the container's driver
    wrote. See `shared.containers.postgres` for the pair."""

    postgres: postgres_request.Postgres


class Enqueue(Strict):
    """A batch of messages for the agent, in order. Tag `2`.

    The one way into it: a batch with no loop running starts one, on its
    messages, and a batch while one runs joins its queue. Answered once,
    by an `enqueue.response.Frame` naming the batch's fate, whenever that
    is known, and then the finish. What the agent says in reply is the
    begin's main stream. See `shared.containers.enqueue`."""

    enqueue: Annotated[
        enqueue_request.ChatRequest | enqueue_request.StructuredDecisionsRequest, Field(discriminator="type")
    ]


class Civilization(Strict):
    """A civilization connection the program opened, by the id the proxy
    announced: the server's half of it. Tag `5`.

    What comes back on it is everything the PROGRAM sends, as
    `civilization.client.Frame`s; its finish is the program's socket ended. See
    `shared.containers.civilization` for the pair."""

    civilization: civilization_request.Civilization


Frame = Postgres | Enqueue | Civilization
"""What the server asks the proxy for once an agent container has begun.
A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `Postgres` |
| `1` | unused |
| `2` | `Enqueue` |
| `3` | unused |
| `4` | unused |
| `5` | `Civilization` |

The first two tags are the same in both begin scopes (the second unused
in each) so a reader of one is a reader of both; what follows is this
family's own exchange, and then the server's half of a civilization
connection, which a tool container's begin has under a tag of its own.
All of them reach INTO the container: the last hop of what a caller
opened on the provider. What comes OUT of the agent (its conversation)
is no channel: it rides the begin's own main stream."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_POSTGRES = 0
_ENQUEUE = 2
_CIVILIZATION = 5


def encode(frame: Frame) -> bytes:
    """The tag, then the ask's own bytes."""
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, postgres_request.encode(frame.postgres))
    if isinstance(frame, Enqueue):
        return tagged(_ENQUEUE, enqueue_request.encode(frame.enqueue))
    return tagged(_CIVILIZATION, civilization_request.encode(frame.civilization))


def decode(data: bytes) -> Frame:
    """An ask out of its payload: no bytes is `empty`, a tag none of these
    is `unexpected_tag`, and a body that does not read its own error."""
    tag, rest = split_tag(data)
    if tag == _POSTGRES:
        return Postgres(postgres=postgres_request.decode(rest))
    if tag == _ENQUEUE:
        return Enqueue(enqueue=enqueue_request.decode(rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_request.decode(rest))
    raise DecodeError("unexpected_tag", tag)
