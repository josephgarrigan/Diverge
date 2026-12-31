// What a server's channel request frame carries for an image push.

import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { tagged } from "../../../../../../wire/encode.js";
import * as blob from "../../../../../../shared/containers/oci/blob/request/request.js";
import * as manifest from "../../../../../../shared/containers/oci/manifest/request/request.js";
import * as prove from "../../../../../../shared/containers/oci/prove/request/request.js";

/**
 * What a provider asks a caller for while it takes a pushed image from
 * it: three of the asks of `shared.containers.oci`, each with the
 * run's own request body and the run's own answer.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `oci_manifest`: at most one frame, the media type and the bytes, then the finish; the empty finish is a digest not held |
 * | `1` | `oci_blob`: the blob's bytes as zero or more frames, each appending, then the finish |
 * | `2` | `oci_prove`: one frame of 32 bytes, or the empty finish for not held |
 *
 * In order: a manifest for the request's digest, and for the platform
 * manifest when that is an index; a blob for each one the provider
 * does not hold; and exactly one proof, always, last.
 */
export type Frame =
  | { readonly oci_manifest: manifest.Request }
  | { readonly oci_blob: blob.Request }
  | { readonly oci_prove: prove.Request };

const OCI_MANIFEST = 0;
const OCI_BLOB = 1;
const OCI_PROVE = 2;

/** A tag, then the ask's own JSON. */
export function encode(frame: Frame): Uint8Array {
  if ("oci_manifest" in frame) {
    return tagged(OCI_MANIFEST, manifest.encode(frame.oci_manifest));
  }
  if ("oci_blob" in frame) {
    return tagged(OCI_BLOB, blob.encode(frame.oci_blob));
  }
  return tagged(OCI_PROVE, prove.encode(frame.oci_prove));
}

/** The tag, then the ask parsed as what it promised; a tag that is none of the three is `unexpected_tag`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case OCI_MANIFEST:
      return { oci_manifest: manifest.Request.parse(valueOf(rest)) };
    case OCI_BLOB:
      return { oci_blob: blob.Request.parse(valueOf(rest)) };
    case OCI_PROVE:
      return { oci_prove: prove.Request.parse(valueOf(rest)) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
