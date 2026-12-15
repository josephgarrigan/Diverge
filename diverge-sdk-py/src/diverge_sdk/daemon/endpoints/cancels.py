"""The daemon protocol's cancels: what each request says of them."""

from __future__ import annotations

import importlib

from diverge_sdk.wire.cancel import NONE, Cancels

__all__ = ["cancels"]

_CANCELS: dict[int, str] = {
    3: "diverge_sdk.daemon.endpoints.agents.message",
    5: "diverge_sdk.daemon.endpoints.agents.list",
    11: "diverge_sdk.daemon.endpoints.agents.templates.list",
    27: "diverge_sdk.daemon.endpoints.tools.templates.list",
    33: "diverge_sdk.daemon.endpoints.providers.list",
    47: "diverge_sdk.daemon.endpoints.accounts.list",
    54: "diverge_sdk.daemon.endpoints.roles.list",
    59: "diverge_sdk.daemon.endpoints.agents.download",
    60: "diverge_sdk.daemon.endpoints.agents.upload",
    67: "diverge_sdk.daemon.endpoints.volumes.list",
    73: "diverge_sdk.daemon.endpoints.volumes.download",
    74: "diverge_sdk.daemon.endpoints.volumes.upload",
    76: "diverge_sdk.daemon.endpoints.agents.filetree",
    80: "diverge_sdk.daemon.endpoints.postgres.list",
    81: "diverge_sdk.daemon.endpoints.tools.connect",
    84: "diverge_sdk.daemon.endpoints.daemons.list",
    89: "diverge_sdk.daemon.endpoints.tools.list",
    94: "diverge_sdk.daemon.endpoints.tools.filetree",
    95: "diverge_sdk.daemon.endpoints.tools.download",
    96: "diverge_sdk.daemon.endpoints.tools.upload",
    109: "diverge_sdk.daemon.endpoints.events.list",
    114: "diverge_sdk.daemon.endpoints.logs",
    115: "diverge_sdk.daemon.endpoints.agents.exec",
    117: "diverge_sdk.daemon.endpoints.tools.exec",
    118: "diverge_sdk.daemon.endpoints.agents.terminal",
    120: "diverge_sdk.daemon.endpoints.tools.terminal",
    122: "diverge_sdk.daemon.endpoints.tools.frontend",
    124: "diverge_sdk.daemon.endpoints.agents.connect",
    125: "diverge_sdk.daemon.endpoints.providers.daemons.list",
    143: "diverge_sdk.daemon.endpoints.providers.daemons.listen",
    144: "diverge_sdk.daemon.endpoints.providers.daemons.message",
    145: "diverge_sdk.daemon.endpoints.images.read",
    157: "diverge_sdk.daemon.endpoints.images.build",
    158: "diverge_sdk.daemon.endpoints.volumes.fuse_serve",
    159: "diverge_sdk.daemon.endpoints.images.list",
    160: "diverge_sdk.daemon.endpoints.images.push",
    164: "diverge_sdk.daemon.endpoints.images.publish",
    165: "diverge_sdk.daemon.endpoints.requests.listen",
    166: "diverge_sdk.daemon.endpoints.requests.create",
    167: "diverge_sdk.daemon.endpoints.images.merge",
    128: "diverge_sdk.daemon.endpoints.identities.login",
    168: "diverge_sdk.daemon.endpoints.postgres.compartments.list",
    176: "diverge_sdk.daemon.endpoints.postgres.compartments.connect",
    174: "diverge_sdk.daemon.endpoints.tools.api",
    61: "diverge_sdk.daemon.endpoints.agents.transfer",
    75: "diverge_sdk.daemon.endpoints.volumes.transfer",
    78: "diverge_sdk.daemon.endpoints.volumes.filetree",
    97: "diverge_sdk.daemon.endpoints.tools.transfer",
}
"""Each request that has a `client.channel_request`, by tag: the module
whose `CANCELS` it states."""


def cancels(payload: bytes) -> Cancels:
    """What each request says of cancels, by its payload: the table a
    connection carrying a daemon's requests is opened with, at either
    end. See `wire.cancel`. The rules:

    1. A request is known by the tag its payload leads with, the one
       `ClientRequest` is decoded by; nothing else of it is read.
    2. A request that has a `client.channel_request` says so itself, in
       the `CANCELS` beside its frame, and this names it.
    3. Every other request (one that answers once, an unknown tag, an
       empty payload) has nothing that is cancelled."""
    if not payload:
        return NONE
    module = _CANCELS.get(payload[0])
    if module is None:
        return NONE
    stated: Cancels = importlib.import_module(module + ".client.channel_request").CANCELS
    return stated
