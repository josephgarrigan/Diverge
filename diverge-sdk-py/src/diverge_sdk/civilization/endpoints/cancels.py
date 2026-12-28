"""The civilization protocol's cancels: what each request says of them."""

from __future__ import annotations

import importlib

from diverge_sdk.wire.cancel import NONE, Cancels

__all__ = ["cancels"]

_CANCELS: dict[int, str] = {
    3: "diverge_sdk.civilization.endpoints.agents.message",
    4: "diverge_sdk.civilization.endpoints.requests.list",
    5: "diverge_sdk.civilization.endpoints.agents.list",
    11: "diverge_sdk.civilization.endpoints.agents.templates.list",
    27: "diverge_sdk.civilization.endpoints.tools.templates.list",
    33: "diverge_sdk.civilization.endpoints.providers.list",
    47: "diverge_sdk.civilization.endpoints.accounts.list",
    54: "diverge_sdk.civilization.endpoints.roles.list",
    59: "diverge_sdk.civilization.endpoints.agents.download",
    60: "diverge_sdk.civilization.endpoints.agents.upload",
    76: "diverge_sdk.civilization.endpoints.agents.filetree",
    80: "diverge_sdk.civilization.endpoints.postgres.list",
    84: "diverge_sdk.civilization.endpoints.civilizations.list",
    89: "diverge_sdk.civilization.endpoints.tools.list",
    94: "diverge_sdk.civilization.endpoints.tools.filetree",
    95: "diverge_sdk.civilization.endpoints.tools.download",
    96: "diverge_sdk.civilization.endpoints.tools.upload",
    109: "diverge_sdk.civilization.endpoints.events.list",
    114: "diverge_sdk.civilization.endpoints.logs",
    115: "diverge_sdk.civilization.endpoints.agents.exec",
    117: "diverge_sdk.civilization.endpoints.tools.exec",
    118: "diverge_sdk.civilization.endpoints.agents.terminal",
    120: "diverge_sdk.civilization.endpoints.tools.terminal",
    122: "diverge_sdk.civilization.endpoints.tools.frontend",
    124: "diverge_sdk.civilization.endpoints.agents.connect",
    145: "diverge_sdk.civilization.endpoints.images.read",
    159: "diverge_sdk.civilization.endpoints.images.list",
    160: "diverge_sdk.civilization.endpoints.images.push",
    164: "diverge_sdk.civilization.endpoints.images.publish",
    166: "diverge_sdk.civilization.endpoints.requests.create",
    167: "diverge_sdk.civilization.endpoints.images.merge",
    128: "diverge_sdk.civilization.endpoints.identities.login",
    168: "diverge_sdk.civilization.endpoints.postgres.compartments.list",
    176: "diverge_sdk.civilization.endpoints.postgres.compartments.connect",
    174: "diverge_sdk.civilization.endpoints.tools.api",
    61: "diverge_sdk.civilization.endpoints.agents.transfer",
    97: "diverge_sdk.civilization.endpoints.tools.transfer",
}
"""Each request that has a `client.channel_request`, by tag: the module
whose `CANCELS` it states."""


def cancels(payload: bytes) -> Cancels:
    """What each request says of cancels, by its payload: the table a
    connection carrying a civilization's requests is opened with, at either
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
