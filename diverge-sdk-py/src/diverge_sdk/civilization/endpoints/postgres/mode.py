"""Which database the civilization serves: its own, or one it dials."""

from __future__ import annotations

from typing import Annotated, Literal

from pydantic import Field, TypeAdapter

from diverge_sdk._model import Model

__all__ = ["Mode", "MODE", "Local", "Remote"]


class Local(Model):
    """A Postgres the civilization runs itself, beside it, on its own machine.
    There is nothing to give: where it is, and as whom the civilization
    reaches it, are the civilization's own."""

    kind: Literal["local"] = "local"


class Remote(Model):
    """A Postgres the civilization dials, wherever the URL says."""

    kind: Literal["remote"] = "remote"
    url: str
    """Where to dial and as whom, as a Postgres URL
    (`postgres://user:password@host:port/database`, with whatever
    parameters the civilization's own driver takes). The civilization dials it anew
    for every container connection, as that connection's other end;
    what it does with the user and the database the container named is
    the civilization's. The server is Postgres 16 or newer, and the role the
    URL names holds `CREATEROLE` and `CREATEDB`, or is a superuser: each
    compartment is a role and a database the civilization makes. One civilization
    serves one server; two on one server are not supported. A password
    in it is kept and never answered: a get reports the URL with the
    password taken out."""


Mode = Annotated[Local | Remote, Field(discriminator="kind")]
"""Which database the civilization splices container connections onto, and
keeps its own records in: its configuration, as a get answers it. On
the wire one object naming its kind: `{"kind":"local"}`, or
`{"kind":"remote","url":...}`."""

MODE: TypeAdapter[Local | Remote] = TypeAdapter(Mode)
