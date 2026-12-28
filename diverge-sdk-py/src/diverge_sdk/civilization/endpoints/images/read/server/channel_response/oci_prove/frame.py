"""The civilization's `oci_prove` channel answers, as its source answered it,
the 32 bytes of the proof over the scope's image:
`shared.containers.oci.prove.response.Frame`, here because this
scope's answer lives here."""

from __future__ import annotations

from diverge_sdk.shared.containers.oci.prove.response.frame import Frame, decode, encode

__all__ = ["Frame", "encode", "decode"]
