"""Answering one server-opened ask, through the caller's answerers.

Not part of the package's surface: the families' `execute`s and
`images.push` use it. One module per exchange, each a function that does
the whole answer (the frames, then the finish) through the handle, and
`answer` the dispatch over `Ask`. Nothing here reports a failure: an
answer that cannot be sent is an answer that ended, and the provider
reads the channel's end for what it is. Nothing retries. An answer that
stopped before its finish (its scope ended, a frame would not encode, an
answerer raised) is still finished here, once, so neither end keeps the
channel."""

from __future__ import annotations

from diverge_sdk.provider.client.answerers import Answerers
from diverge_sdk.provider.client.oci_store import OciStore
from diverge_sdk.shared.containers.request.image import Image
from diverge_sdk.wire.client.handle import Handle

from .. import ask as asks
from ..encoders import Encoders
from ..writes import Writes
from . import daemon, fuse, mcp, oci, postgres, registration, write
from .send import Stop, finish

__all__ = ["answer", "answer_oci"]


async def answer(
    handle: Handle,
    scope: int,
    channel: int,
    ask: asks.Ask,
    image: Image,
    writes: Writes,
    answerers: Answerers,
    encoders: Encoders,
) -> None:
    """Answer `ask` on `channel` of `scope`, whose image (the run's) is
    `image`: what a manifest or a blob, asked by digest alone, belongs
    to."""
    try:
        await _dispatch(handle, scope, channel, ask, image, writes, answerers, encoders)
    except Exception:
        await _finish_quietly(handle, scope, channel)


async def _dispatch(
    handle: Handle,
    scope: int,
    channel: int,
    ask: asks.Ask,
    image: Image,
    writes: Writes,
    answerers: Answerers,
    encoders: Encoders,
) -> None:
    if isinstance(ask, asks.OciManifest):
        return await oci.manifest(handle, scope, channel, image, ask.digest, answerers.oci)
    if isinstance(ask, asks.OciBlob):
        return await oci.blob(handle, scope, channel, image, ask.digest, answerers.oci)
    if isinstance(ask, asks.OciHas):
        return await oci.has(handle, scope, channel, ask.image, answerers.oci)
    if isinstance(ask, asks.OciProve):
        return await oci.prove(handle, scope, channel, image, ask.request, answerers.oci)
    if isinstance(ask, asks.Registration):
        return await registration.registration(
            handle, scope, channel, ask.id, ask.dependencies, ask.permissions, answerers.registrar
        )
    if isinstance(ask, asks.Write):
        return await write.write(handle, scope, channel, ask.write_id, writes, encoders)
    if isinstance(ask, asks.Postgres):
        return await postgres.postgres(handle, scope, channel, ask.connect, answerers.postgres, encoders)
    if isinstance(ask, asks.Daemon):
        return await daemon.daemon(handle, scope, channel, ask.connection_id, answerers.daemon, encoders)
    if isinstance(ask, asks.McpListTools):
        return await mcp.list_tools(handle, scope, channel, ask.params, answerers.mcp)
    if isinstance(ask, asks.McpListResources):
        return await mcp.list_resources(handle, scope, channel, ask.params, answerers.mcp)
    if isinstance(ask, asks.McpCallTool):
        return await mcp.call_tool(handle, scope, channel, ask.params, answerers.mcp)
    if isinstance(ask, asks.McpReadResource):
        return await mcp.read_resource(handle, scope, channel, ask.params, answerers.mcp)
    if isinstance(ask, asks.McpNotifications):
        return await mcp.notifications(handle, scope, channel, answerers.mcp)
    if isinstance(ask, asks.FuseRead):
        return await fuse.read(handle, scope, channel, ask.id, ask.path, ask.offset, ask.length, answerers.fuse)
    if isinstance(ask, asks.FuseWrite):
        return await fuse.write(handle, scope, channel, ask.id, ask.path, ask.offset, ask.bytes, answerers.fuse)
    if isinstance(ask, asks.FuseList):
        return await fuse.list(handle, scope, channel, ask.id, ask.path, answerers.fuse)
    if isinstance(ask, asks.FuseRemove):
        return await fuse.remove(handle, scope, channel, ask.id, ask.path, answerers.fuse)
    if isinstance(ask, asks.FuseRename):
        return await fuse.rename(handle, scope, channel, ask.id, ask.from_, ask.to, answerers.fuse)
    if isinstance(ask, asks.FuseMkdir):
        return await fuse.mkdir(handle, scope, channel, ask.id, ask.path, answerers.fuse)
    if isinstance(ask, asks.FuseStat):
        return await fuse.stat(handle, scope, channel, ask.id, ask.path, answerers.fuse)
    if isinstance(ask, asks.FuseTruncate):
        return await fuse.truncate(handle, scope, channel, ask.id, ask.path, ask.size, answerers.fuse)
    return await fuse.setattr(handle, scope, channel, ask.id, ask.path, ask.attrs, answerers.fuse)


async def answer_oci(handle: Handle, scope: int, channel: int, ask: asks.Ask, image: Image, store: OciStore) -> None:
    """Answer `ask` on `channel` of `scope` from `store` alone: what a
    scope whose provider asks only for an image answers with (an
    `images.push`, whose image is `image`). The OCI asks are answered as
    a run answers them; any other ask is one this end cannot serve, and
    is finished with nothing before it."""
    try:
        if isinstance(ask, asks.OciManifest):
            return await oci.manifest(handle, scope, channel, image, ask.digest, store)
        if isinstance(ask, asks.OciBlob):
            return await oci.blob(handle, scope, channel, image, ask.digest, store)
        if isinstance(ask, asks.OciHas):
            return await oci.has(handle, scope, channel, ask.image, store)
        if isinstance(ask, asks.OciProve):
            return await oci.prove(handle, scope, channel, image, ask.request, store)
        raise Stop()
    except Exception:
        await _finish_quietly(handle, scope, channel)


async def _finish_quietly(handle: Handle, scope: int, channel: int) -> None:
    """The finish of an answer that stopped short, whatever comes of it."""
    try:
        await finish(handle, scope, channel)
    except Stop:
        pass
