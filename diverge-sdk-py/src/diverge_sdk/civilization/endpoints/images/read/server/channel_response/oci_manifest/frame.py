"""The civilization's `oci_manifest` channel answers, as its source answered
it, a manifest the scope's image reaches, with its media type:
`shared.containers.oci.manifest.response.Frame`, here because this
scope's answer lives here."""

from __future__ import annotations

from diverge_sdk.shared.containers.oci.manifest.response.frame import Frame, decode, encode

__all__ = ["Frame", "encode", "decode"]
