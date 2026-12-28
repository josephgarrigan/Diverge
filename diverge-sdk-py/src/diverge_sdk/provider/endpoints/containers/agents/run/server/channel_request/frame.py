"""What a server's channel request frame carries for an agent container
run."""

from __future__ import annotations

from typing import Annotated

from mcp_types import CallToolRequestParams, PaginatedRequestParams, ReadResourceRequestParams
from pydantic import PlainSerializer, TypeAdapter

from diverge_sdk._model import Strict
from diverge_sdk.shared.containers.civilization.request import civilization as civilization_req
from diverge_sdk.shared.containers.oci.blob.request import request as oci_blob
from diverge_sdk.shared.containers.oci.has.request import request as oci_has
from diverge_sdk.shared.containers.oci.manifest.request import request as oci_manifest
from diverge_sdk.shared.containers.oci.prove.request import request as oci_prove
from diverge_sdk.shared.containers.postgres.request import connect as connect_req
from diverge_sdk.shared.containers.registration.request import request as registration
from diverge_sdk.shared.containers.write_bytes.request import request as write_bytes
from diverge_sdk.shared.mcp._json import plain
from diverge_sdk.shared.mcp.call_tool.request import request as call_tool
from diverge_sdk.shared.mcp.list_resources.request import request as list_resources
from diverge_sdk.shared.mcp.list_tools.request import request as list_tools
from diverge_sdk.shared.mcp.notifications.request import request as notifications
from diverge_sdk.shared.mcp.read_resource.request import request as read_resource
from diverge_sdk.wire.decode import DecodeError, split_tag
from diverge_sdk.wire.encode import tagged

__all__ = [
    "Frame",
    "FRAME",
    "OciManifest",
    "OciBlob",
    "OciHas",
    "Registration",
    "Write",
    "Postgres",
    "McpListTools",
    "McpListResources",
    "McpCallTool",
    "McpReadResource",
    "McpNotifications",
    "OciProve",
    "Civilization",
    "encode",
    "decode",
]


class OciManifest(Strict):
    """A manifest of the run's image, by digest. Tag `0`.

    Opened when the provider takes the image from the caller, and opened
    by the container RUNTIME's appetite rather than the provider's: the
    provider's registry serves the pull, and a manifest its store does
    not hold becomes one of these. See `shared.containers.oci`."""

    oci_manifest: oci_manifest.Request


class OciBlob(Strict):
    """A blob of the run's image, by digest. Tag `1`.

    The other half of a pull; see `shared.containers.oci`."""

    oci_blob: oci_blob.Request


class OciHas(Strict):
    """Whether the caller holds an image, and under what name. Tag `2`.

    Carries the run's own `Image`, its digest and its references. Opened
    by a provider that would take the image from the caller, before it
    asks for anything of it; see `shared.containers.oci.has`."""

    oci_has: oci_has.Request


class Registration(Strict):
    """Register the container: deploy the dependencies it declared, and
    hold it to the permissions it declared. Tag `3`.

    Opened once, after the proxy's `Begun` carried a non-empty list of
    dependencies or of permissions, and before the id; answered once,
    deployed or why not, and the id follows a deploy. See
    `shared.containers.registration`."""

    registration: registration.Request


class Write(Strict):
    """Send the content for a write. Tag `4`.

    Opened in answer to a write the caller started. A write cannot carry
    its own content (only a responder can finish a channel) so the bytes
    travel as responses on this one. See `shared.containers.write_bytes`."""

    write: write_bytes.Request


class Postgres(Strict):
    """The provider's half of a database connection the container
    opened. Tag `5`. The id the provider minted, and the scope the
    container's driver dialled: the caller takes the scope from here.

    What comes back is everything the database says; the caller opens
    the other half, or declines. See `shared.containers.postgres`."""

    postgres: connect_req.Connect


class McpListTools(Strict):
    """What tools the caller's servers have. Tag `6`.

    The container asking OUTWARD: an agent's tool calls go to servers
    that live with the caller, so the five exchanges in `shared.mcp`
    travel this direction too."""

    mcp_list_tools: Annotated[PaginatedRequestParams | None, PlainSerializer(plain)]


class McpListResources(Strict):
    """What resources they have. Tag `7`."""

    mcp_list_resources: Annotated[PaginatedRequestParams | None, PlainSerializer(plain)]


class McpCallTool(Strict):
    """Run one of their tools. Tag `8`."""

    mcp_call_tool: Annotated[CallToolRequestParams, PlainSerializer(plain)]


class McpReadResource(Strict):
    """Read one of their resources. Tag `9`."""

    mcp_read_resource: Annotated[ReadResourceRequestParams, PlainSerializer(plain)]


class McpNotifications(Strict):
    """Everything they say on their own account. Tag `10`. Carries
    nothing: `shared.mcp.notifications.request.Request` is `None`."""

    mcp_notifications: None = None


class OciProve(Strict):
    """The proof that the caller holds the image it supplied: the nonce
    check. Tag `20`.

    Opened last, once, whenever the provider took the run's image from
    the caller (whether or not it pulled any byte of it) and never for
    an image from the caller's Store or from a registry. Answered with
    one frame of 32 bytes, or the empty finish for not held; a proof
    that differs from the provider's own fails the run with
    `proof_failed`. See `shared.containers.oci.prove`."""

    oci_prove: oci_prove.Request


class Civilization(Strict):
    """A civilization connection the program opened, by the id the provider
    minted. Tag `21`.

    This half is the proxy's, relayed under an id of the provider's.
    What comes back on it is everything the CIVILIZATION says, as
    `shared.containers.civilization.server.Frame`s; its finish is the
    connection closed, and an empty finish is the connection declined.
    See `shared.containers.civilization` for the pair."""

    civilization: civilization_req.Civilization


Frame = (
    OciManifest
    | OciBlob
    | OciHas
    | Registration
    | Write
    | Postgres
    | McpListTools
    | McpListResources
    | McpCallTool
    | McpReadResource
    | McpNotifications
    | OciProve
    | Civilization
)
"""What a provider asks a caller for while an agent container runs.

A payload leads with one byte saying which, and the rest is that
variant's own bytes.

| tag | asks for |
|-----|----------|
| `0` | `OciManifest` |
| `1` | `OciBlob` |
| `2` | `OciHas` |
| `3` | `Registration` |
| `4` | `Write` |
| `5` | `Postgres` |
| `6` | `McpListTools` |
| `7` | `McpListResources` |
| `8` | `McpCallTool` |
| `9` | `McpReadResource` |
| `10` | `McpNotifications` |
| `11` | unused |
| `12` | unused |
| `13` | unused |
| `14` | unused |
| `15` | unused |
| `16` | unused |
| `17` | unused |
| `18` | unused |
| `19` | unused |
| `20` | `OciProve` |
| `21` | `Civilization` |

Thirteen. Six are the provider's own asks (whether the caller holds an image,
its manifest and blobs, the container's registration, a write's content, and the
proof that the caller holds the image, numbered last because it came last) and
the rest are the CONTAINER's, relayed: its database connections, its tool calls
outward to the caller's MCP servers, and its civilization connection, numbered
after the proof because it came after. The unused tags once carried what a mount
asked of the caller, and are never given to another request. The OCI,
registration and MCP bodies are JSON; a write's and a civilization connection's
id four bytes, big-endian; a database connection's id the same four, then its
scope's one byte.

Each variant is a model of one member, named as the variant: what
`containers.client.ask.of` reads."""

FRAME: TypeAdapter[Frame] = TypeAdapter(Frame)

_OCI_MANIFEST = 0
_OCI_BLOB = 1
_OCI_HAS = 2
_REGISTRATION = 3
_WRITE = 4
_POSTGRES = 5
_MCP_LIST_TOOLS = 6
_MCP_LIST_RESOURCES = 7
_MCP_CALL_TOOL = 8
_MCP_READ_RESOURCE = 9
_MCP_NOTIFICATIONS = 10
_OCI_PROVE = 20
_CIVILIZATION = 21


def encode(frame: Frame) -> bytes:
    """One byte of tag, then the ask's own bytes. """
    if isinstance(frame, OciManifest):
        return tagged(_OCI_MANIFEST, oci_manifest.encode(frame.oci_manifest))
    if isinstance(frame, OciBlob):
        return tagged(_OCI_BLOB, oci_blob.encode(frame.oci_blob))
    if isinstance(frame, OciHas):
        return tagged(_OCI_HAS, oci_has.encode(frame.oci_has))
    if isinstance(frame, Registration):
        return tagged(_REGISTRATION, registration.encode(frame.registration))
    if isinstance(frame, Write):
        return tagged(_WRITE, write_bytes.encode(frame.write))
    if isinstance(frame, Postgres):
        return tagged(_POSTGRES, connect_req.encode_connect(frame.postgres))
    if isinstance(frame, McpListTools):
        return tagged(_MCP_LIST_TOOLS, list_tools.encode(frame.mcp_list_tools))
    if isinstance(frame, McpListResources):
        return tagged(_MCP_LIST_RESOURCES, list_resources.encode(frame.mcp_list_resources))
    if isinstance(frame, McpCallTool):
        return tagged(_MCP_CALL_TOOL, call_tool.encode(frame.mcp_call_tool))
    if isinstance(frame, McpReadResource):
        return tagged(_MCP_READ_RESOURCE, read_resource.encode(frame.mcp_read_resource))
    if isinstance(frame, McpNotifications):
        return tagged(_MCP_NOTIFICATIONS, notifications.encode(frame.mcp_notifications))
    if isinstance(frame, OciProve):
        return tagged(_OCI_PROVE, oci_prove.encode(frame.oci_prove))
    return tagged(_CIVILIZATION, civilization_req.encode(frame.civilization))


def decode(data: bytes) -> Frame:
    """The frame out of its payload; a tag that names no ask is the
    `unexpected_tag` error, a body that will not read its own error."""
    tag, rest = split_tag(data)
    if tag == _OCI_MANIFEST:
        return OciManifest(oci_manifest=oci_manifest.decode(rest))
    if tag == _OCI_BLOB:
        return OciBlob(oci_blob=oci_blob.decode(rest))
    if tag == _OCI_HAS:
        return OciHas(oci_has=oci_has.decode(rest))
    if tag == _REGISTRATION:
        return Registration(registration=registration.decode(rest))
    if tag == _WRITE:
        return Write(write=write_bytes.decode(rest))
    if tag == _POSTGRES:
        return Postgres(postgres=connect_req.decode_connect(rest))
    if tag == _MCP_LIST_TOOLS:
        return McpListTools(mcp_list_tools=list_tools.decode(rest))
    if tag == _MCP_LIST_RESOURCES:
        return McpListResources(mcp_list_resources=list_resources.decode(rest))
    if tag == _MCP_CALL_TOOL:
        return McpCallTool(mcp_call_tool=call_tool.decode(rest))
    if tag == _MCP_READ_RESOURCE:
        return McpReadResource(mcp_read_resource=read_resource.decode(rest))
    if tag == _MCP_NOTIFICATIONS:
        return McpNotifications(mcp_notifications=notifications.decode(rest))
    if tag == _OCI_PROVE:
        return OciProve(oci_prove=oci_prove.decode(rest))
    if tag == _CIVILIZATION:
        return Civilization(civilization=civilization_req.decode(rest))
    raise DecodeError("unexpected_tag", tag)
