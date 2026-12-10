"""The Diverge SDK: one package for everything that crosses a Diverge
wire, module for module the mirror of the Rust crate `diverge-sdk`.

`wire` is what every protocol is spoken over. `shared` is the shapes
more than one endpoint is made of. `daemon`, `provider` and
`container_proxy` are the three protocols. `identities`,
`identity_diverge_network`, `file_lock`, `process` and
`postgres_supervisor` are what a host has. Every one of them is loaded
when it is first named.
"""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

__all__ = ["CHUNK_SIZE", "__version__"]

__version__ = "1.0.3"

CHUNK_SIZE = 2 * 1024 * 1024
"""The most bytes one frame of content carries, anywhere in this
package: a container file read out or written in, a transfer's chunk.
The SENDER's rule alone: content larger than this leaves as adjacent
frames, and every receiver is chunk-naive and never measures."""

if TYPE_CHECKING:
    from . import (
        container_proxy as container_proxy,
        daemon as daemon,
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
            "daemon",
            "provider",
            "container_proxy",
            "identities",
            "identity_diverge_network",
            "file_lock",
            "process",
            "postgres_supervisor",
        ),
    )
