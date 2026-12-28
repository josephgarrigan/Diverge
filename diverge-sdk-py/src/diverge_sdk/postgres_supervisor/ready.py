"""What goes out on the supervisor's stdout."""

from __future__ import annotations

from typing import Literal

from diverge_sdk._model import Model

__all__ = ["Ready"]


class Ready(Model):
    """The one line the supervisor's stdout ever carries, written when
    the postmaster accepts: `{"type":"ready","url":"..."}`."""

    type: Literal["ready"] = "ready"
    url: str
    """Where the cluster is and how to reach it as its superuser:
    `postgresql://postgres:<password>@127.0.0.1:<port>`, the password
    percent-encoded, and no database named -- the civilization names its
    own."""

    @classmethod
    def new(cls, password: str, port: int) -> Ready:
        """The line for a cluster whose superuser password is
        `password`, on `port`."""
        return cls(url=f"postgresql://postgres:{_percent_encode(password)}@127.0.0.1:{port}")


def _percent_encode(password: str) -> str:
    """`password` as a URL's userinfo may carry it: unreserved bytes as
    they are, every other UTF-8 byte as `%XX`."""
    from urllib.parse import quote

    # `quote` with nothing safe leaves exactly `A-Z a-z 0-9 - . _ ~`.
    return quote(password, safe="")
