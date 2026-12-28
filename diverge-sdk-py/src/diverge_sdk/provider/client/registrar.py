"""What a container declares at registration, served by the caller."""

from __future__ import annotations

from typing import Protocol

from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.containers.registration.response import frame as registration
from diverge_sdk.shared.permission.grant import Grant

__all__ = ["Registrar"]


class Registrar(Protocol):
    """The caller's answer to a provider asking it to register a
    container: deploy the dependencies its program declared, and hold it
    to the permissions it declared.

    Each dependency is a tool container the caller runs (a
    `containers.tools.run` from the template's image, limits and arguments, on a
    provider the caller chooses, on the database and under the grants it names)
    and serves to the container under the template's id among the MCP servers it
    answers the container's tool calls with. Each permission is a grant the
    container's program holds over the caller for the run, an agent's or a
    tool's, and the whole of what it may ask. The provider asks once per run,
    before the id, and only when the container declared at least one of either;
    the run goes on to its id on `"deployed"` (the Rust's `Ok`) and ends, the
    container stopped, on the `ErrorVariant` (the Rust's `Err`), the error
    carried to the caller as the caller's policy: the answer is the
    registration's own response frame, since the error is a JSON value that may
    be `null`. One that raises
    refuses with its words."""

    async def register(self, id: str, dependencies: list[Template], permissions: list[Grant]) -> registration.Frame:
        """Run every dependency for the container running under `id` on
        the provider that asks (the id its run will answer, told first so
        the caller can serve the container's paths into the dependencies)
        and hold the container to `permissions`; or say why not."""
        ...
