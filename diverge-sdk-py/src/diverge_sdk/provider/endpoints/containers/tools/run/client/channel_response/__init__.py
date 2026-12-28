"""What a caller sends back during a run, one module per kind of
channel the provider opens.

`oci_has` says whether the caller holds the image and under what name,
`oci_manifest` and `oci_blob` hand it over when the provider takes it
from there, and `oci_prove` proves the caller holds it; `write_bytes`
streams the content of a file being written. The rest answer the CONTAINER,
relayed: `postgres` is what its database said, and `civilization` the server
frames that answer a frame of its civilization connection."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        civilization as civilization,
        oci_blob as oci_blob,
        oci_has as oci_has,
        oci_manifest as oci_manifest,
        oci_prove as oci_prove,
        postgres as postgres,
        write_bytes as write_bytes,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(
        __name__,
        (
            "civilization",
            "oci_blob",
            "oci_has",
            "oci_manifest",
            "oci_prove",
            "postgres",
            "write_bytes",
        ),
    )
