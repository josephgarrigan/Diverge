"""One ask a run scope's provider makes, owned."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any, TypeAlias

from mcp_types import CallToolRequestParams, PaginatedRequestParams, ReadResourceRequestParams
from pydantic import BaseModel

from diverge_sdk.shared.containers.dependencies.template import Template
from diverge_sdk.shared.containers.oci.prove.request import request as prove
from diverge_sdk.shared.containers.postgres.request.connect import Connect
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.shared.permission.grant import Grant

__all__ = [
    "Ask",
    "OciManifest",
    "OciBlob",
    "OciHas",
    "OciProve",
    "Registration",
    "Write",
    "Postgres",
    "Civilization",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "McpNotifications",
    "of",
]


@dataclass(frozen=True, slots=True)
class OciManifest:
    """A manifest of the scope's image, by digest."""

    digest: str


@dataclass(frozen=True, slots=True)
class OciBlob:
    """A blob of the scope's image, by digest."""

    digest: str


@dataclass(frozen=True, slots=True)
class OciHas:
    """Whether the caller holds an image: the image the ask names."""

    image: Image


@dataclass(frozen=True, slots=True)
class OciProve:
    """The proof that the caller holds the scope's image: the platform
    manifest's digest when its digest names an index, and the nonce."""

    request: prove.Request


@dataclass(frozen=True, slots=True)
class Registration:
    """The container's registration: the dependencies it declared, to
    deploy, and the permissions it holds, with the run's id."""

    id: str
    """The run's id, told before the id response."""
    dependencies: list[Template] = field(default_factory=list[Template])
    """The tool templates declared, in the order declared; empty for a
    tool container."""
    permissions: list[Grant] = field(default_factory=list[Grant])
    """The grants the program holds over the caller, in the order
    declared, an agent container's or a tool container's."""


@dataclass(frozen=True, slots=True)
class Write:
    """The content of a write this caller started, by its id."""

    write_id: int


@dataclass(frozen=True, slots=True)
class Postgres:
    """A database connection the container opened: the id the provider
    minted, and the scope the container's driver dialled."""

    connect: Connect


@dataclass(frozen=True, slots=True)
class Civilization:
    """A civilization connection the container's program opened, by the id the
    provider minted."""

    connection_id: int


@dataclass(frozen=True, slots=True)
class McpListTools:
    """`tools/list`."""

    params: PaginatedRequestParams | None


@dataclass(frozen=True, slots=True)
class McpListResources:
    """`resources/list`."""

    params: PaginatedRequestParams | None


@dataclass(frozen=True, slots=True)
class McpCallTool:
    """`tools/call`."""

    params: CallToolRequestParams


@dataclass(frozen=True, slots=True)
class McpReadResource:
    """`resources/read`."""

    params: ReadResourceRequestParams


@dataclass(frozen=True, slots=True)
class McpNotifications:
    """The servers' notifications, for as long as the channel lives."""


Ask: TypeAlias = (
    OciManifest
    | OciBlob
    | OciHas
    | OciProve
    | Registration
    | Write
    | Postgres
    | Civilization
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | McpNotifications
)
"""A server-opened channel request on a run scope, owned: what the
serving loop hands to a task.

The two families' `server.channel_request.Frame`s carry the same asks
with the same payloads, each family less what its container never asks
(the agents family has the five MCP exchanges outward, which a tool
container never makes; both have the civilization connection, and both the
registration, a tool's with no dependencies in it); this is the one form
both convert into (`of`), so the answer to each is written once. Which
family it came from does not matter to the answer: the caller's stores,
servers and dialer are the same behind either."""


def of(frame: BaseModel) -> Ask:
    """Either family's server-opened ask, read into the one owned form:
    the Rust's two `From` impls. `frame` is a variant of either family's
    `server.channel_request.Frame`, a model of one member named as the
    variant; a model that is no such variant is a `ValueError`."""
    fields = type(frame).model_fields
    if len(fields) != 1:
        raise ValueError(f"{type(frame).__name__} is no ask")
    name = next(iter(fields))
    value: Any = getattr(frame, name)
    if name == "oci_manifest":
        return OciManifest(value.digest)
    if name == "oci_blob":
        return OciBlob(value.digest)
    if name == "oci_has":
        return OciHas(value)
    if name == "oci_prove":
        return OciProve(value)
    if name == "registration":
        return Registration(value.id, list(value.dependencies), list(value.permissions))
    if name == "write":
        return Write(value.write_id)
    if name == "postgres":
        return Postgres(value)
    if name == "civilization":
        return Civilization(value.connection_id)
    if name == "mcp_list_tools":
        return McpListTools(value)
    if name == "mcp_list_resources":
        return McpListResources(value)
    if name == "mcp_call_tool":
        return McpCallTool(value)
    if name == "mcp_read_resource":
        return McpReadResource(value)
    if name == "mcp_notifications":
        return McpNotifications()
    raise ValueError(f"{type(frame).__name__} is no ask")
