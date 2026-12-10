"""A run the program asks for itself: `POST /autonomous`.

An agent's runs are the proxy's to start: it posts the program's `/run`
and relays the stream, whose start and end are the agent's `active` and
`inactive`. A run is started on the messages the caller sends, on a
structured decision, and, by this, on nothing: the program asks, and the
proxy posts `/run` with `{"type":"autonomous"}`, a run the program works
on its own. Who starts the stream, and so the agent's activity, is still
the proxy; what this adds is that the program may ask for one.

Not flattened into the package: the Rust's module adds a method to the
client and nothing public, and `Client.autonomous` is that method here."""

from __future__ import annotations

import httpx

from .error import Error
from .inside_port import url

__all__: list[str] = []

_AUTONOMOUS = "/autonomous"
"""The path the proxy takes a request for a run of the program's own on."""


async def autonomous() -> None:
    """What `Client.autonomous` does: see it."""
    # The loopback is dialled directly: no proxy from the environment,
    # and no deadline.
    try:
        async with httpx.AsyncClient(timeout=None, trust_env=False) as http:
            response = await http.post(url(_AUTONOMOUS))
    except httpx.HTTPError as cause:
        raise Error("autonomous") from cause
    if not response.is_success:
        raise Error("autonomous_refused", status=response.status_code)
