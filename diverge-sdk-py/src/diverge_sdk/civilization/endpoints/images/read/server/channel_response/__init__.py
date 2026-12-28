"""What the civilization sends back on the channels a caller opens on its oci
scope, one module per kind: the provider scope's own answers, as the
source answered them — save the document and the three icons, which
the civilization answers from its own record where it has one. The cancel is
answered with a bare finish."""

from typing import TYPE_CHECKING

from diverge_sdk._lazy import submodules

if TYPE_CHECKING:
    from . import (
        icon_512 as icon_512,
        icon_64 as icon_64,
        icon_svg as icon_svg,
        info as info,
        oci_blob as oci_blob,
        oci_manifest as oci_manifest,
        oci_prove as oci_prove,
    )

if not TYPE_CHECKING:
    __getattr__, __dir__ = submodules(__name__, ("icon_512", "icon_64", "icon_svg", "info", "oci_blob", "oci_manifest", "oci_prove",))
