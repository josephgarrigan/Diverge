// One image in the caller's Store.

import { z } from "zod";
import type { Reader, Writer } from "../../../../postcard.js";
import { Reference } from "../../../../../../shared/containers/request/reference.js";
import { readReference, readStrings, writeReference, writeStrings } from "../../../codec.js";

/**
 * An image the caller owns in its Store on the provider: one it built
 * or pushed there, by its digest.
 *
 * `digest` is what it is, and the only way it is named; `bytes` how big
 * it is; `created` when the caller came to own it; `manifest_platforms`
 * the platforms its manifest names; `platforms` those of them the
 * caller holds; and `references` where the caller has published it.
 * That is the whole of what a listing says about one. What the image
 * says of itself is in its own `/.diverge/DIVERGE.md`, which a `read`
 * answers. The bytes under a digest never change, so a listing tells an
 * image added and removed — and changed when a push adds platforms to
 * what is held of it, when a delete that names platforms takes some of
 * them from it, and when a publish adds a reference, and for nothing
 * else.
 *
 * On the wire, postcard, its members in this order.
 */
export const Image = z.object({
  /** The manifest digest of the image as the provider holds it, `<algorithm>:<hex>`: what a container request names, and the key of the listing. */
  digest: z.string(),
  /** Its size in BYTES: every blob it reaches and its manifests, as the provider counts them. */
  bytes: z.number().int().nonnegative(),
  /** When the caller came to own it — the push or the merge ended — in SECONDS since the Unix epoch. */
  created: z.number().int().nonnegative(),
  /** The platforms the image's manifest names, in the manifest's order: what the digest is for, and never changes. */
  manifest_platforms: z.array(z.string()),
  /** The platforms the caller holds of it, in the same order: equal to `manifest_platforms`, the image is whole; fewer, a push adds the rest and a publish is refused until it does. */
  platforms: z.array(z.string()),
  /** Where the caller has published it: each a registry and a repository path there, each once, in the order published. */
  references: z.array(Reference),
});
export type Image = z.infer<typeof Image>;

/** Keyed by the digest: one image is one digest in one caller's Store. */
export function key(image: Image): string {
  return image.digest;
}

/** The image as postcard: its members in declaration order. */
export function writeImage(writer: Writer, image: Image): void {
  writer.string(image.digest).varint(image.bytes).varint(image.created);
  writeStrings(writer, image.manifest_platforms);
  writeStrings(writer, image.platforms);
  writer.seq(image.references, writeReference);
}

/** The image, read from postcard. */
export function readImage(reader: Reader): Image {
  return {
    digest: reader.string(),
    bytes: reader.varint(),
    created: reader.varint(),
    manifest_platforms: readStrings(reader),
    platforms: readStrings(reader),
    references: reader.seq(readReference),
  };
}
