"""What image an agent is made from: a digest, and where its bytes may
be fetched."""

from __future__ import annotations

from pydantic import Field

from diverge_sdk._model import Model, is_empty

from .reference import Reference

__all__ = ["Image"]


class Image(Model):
    """The image, by its manifest digest and the references under which
    its bytes may be fetched.

    The digest is the image: a digest cannot be repointed at different
    content, so an image means the same bytes every time, wherever they
    come from, and the agent runs the image the digest names and no
    other. The references are not the image: the same bytes sit under
    different names on different registries, and a template's id hashes
    the image with none (see `hashed`).

    Who supplies the bytes is not the caller's: the civilization asks a
    provider for the image, references and all, and the provider holds it
    already, pulls it from a referenced registry its policy lists, or
    takes it from the civilization; a caller learns only whether the agent
    runs."""

    digest: str
    """The manifest digest, `<algorithm>:<hex>`: what identifies the
    image, since a runtime hashes what it pulls, so a source serving
    other bytes under it fails before anything runs."""
    references: list[Reference] = Field(default_factory=list[Reference], exclude_if=is_empty)
    """Where the bytes may be fetched, each a registry and a path there:
    see `Reference`. Absent when there are none."""

    def hashed(self) -> Image:
        """The image as a template's id hashes it: the digest with no
        references, so that one image under any names hashes the same."""
        return Image(digest=self.digest)
