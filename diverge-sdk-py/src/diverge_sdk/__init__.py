"""The Diverge SDK: one package for everything that crosses a Diverge
wire, module for module the mirror of the Rust crate `diverge-sdk`.

`wire` is what every protocol is spoken over. `shared` is the shapes
more than one endpoint is made of. `civilization`, `provider` and
`container_proxy` are the three protocols. `identities`,
`identity_diverge_network`, `file_lock`, `process` and
`postgres_supervisor` are what a host has. Every one of them is loaded
when it is first named.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

__all__ = ["AHEAD", "CHUNK_SIZE", "__version__"]

__version__ = "1.1.2"

CHUNK_SIZE = 64 * 1024
"""The most bytes one frame of content carries, anywhere in this
package: a container file read out or written in, a transfer's chunk.
The SENDER's rule alone: content larger than this leaves as adjacent
frames, and every receiver is chunk-naive and never measures."""

AHEAD = 64
"""How many frames a sender may have on one stream that its reader's
consumer has not yet taken: the room every stream opens with (see
`wire.credit`). With `CHUNK_SIZE` it bounds what one stream may have in
flight, `AHEAD * CHUNK_SIZE`."""

if TYPE_CHECKING:
    from . import (
        container_proxy as container_proxy,
        civilization as civilization,
        file_lock as file_lock,
        identities as identities,
        identity_diverge_network as identity_diverge_network,
        postgres_supervisor as postgres_supervisor,
        process as process,
        provider as provider,
        shared as shared,
        wire as wire,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            "wire",
            "shared",
            "civilization",
            "provider",
            "container_proxy",
            "identities",
            "identity_diverge_network",
            "file_lock",
            "process",
            "postgres_supervisor",
        ),
    )
