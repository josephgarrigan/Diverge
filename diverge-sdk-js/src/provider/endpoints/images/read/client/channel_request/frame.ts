// The channels a caller opens on a read scope.

import { DecodeError, valueOf, splitTag } from "../../../../../../wire/decode.js";
import { tagged } from "../../../../../../wire/encode.js";
import { channelCancel, channelOf, scope, withChannels, type Cancels } from "../../../../../../wire/cancel.js";
import * as blob from "../../../../../../shared/containers/oci/blob/request/request.js";
import * as manifest from "../../../../../../shared/containers/oci/manifest/request/request.js";
import * as prove from "../../../../../../shared/containers/oci/prove/request/request.js";

/**
 * What a caller asks for on a read scope answered held: three of the
 * asks of `shared.containers.oci`, each over the scope's image, the
 * cancel that ends the scope, the image's own document, its three
 * icons, the word to look no further, and the cancel of one blob.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `oci_manifest`: a manifest by digest; one frame, or the empty finish |
 * | `1` | `oci_blob`: a blob by digest; pieces, each appending, then the finish |
 * | `2` | `oci_prove`: the proof over the image; one frame of 32 bytes, or the empty finish |
 * | `3` | `cancel`: carries nothing; the scope's cancel, needing no room and acted on where it arrives: a bare finish answers its channel, then the scope's finish, and nothing else |
 * | `4` | `info`: carries nothing; one frame, the image's `/.diverge/DIVERGE.md` parsed, that it ships none, an error, or that it is too large |
 * | `5` | `icon_svg`: carries nothing; one frame, the image's `/.diverge/icon.svg`, that there is none, an error, or that it is too large |
 * | `6` | `icon_512`: the same, of `/.diverge/icon-512.png` |
 * | `7` | `icon_64`: the same, of `/.diverge/icon-64.png` |
 * | `8` | `enough`: carries nothing; a civilization looks no further, lets go of every source it has not kept and settles the scope; answered with the finish alone. A provider, which looks once, does nothing |
 * | `9` | `oci_blob_cancel`: the number of an `oci_blob` channel, a `u32` big-endian; that blob's cancel, needing no room and acted on where it arrives: a bare finish answers it, and the blob's channel ends with its finish and nothing more |
 */
export type Frame =
  | { readonly oci_manifest: manifest.Request }
  | { readonly oci_blob: blob.Request }
  | { readonly oci_prove: prove.Request }
  | "cancel"
  | "info"
  | "icon_svg"
  | "icon_512"
  | "icon_64"
  | "enough"
  | { readonly oci_blob_cancel: number };

const OCI_MANIFEST = 0;
const OCI_BLOB = 1;
const OCI_PROVE = 2;
const CANCEL = 3;
const INFO = 4;
const ICON_SVG = 5;
const ICON_512 = 6;
const ICON_64 = 7;
const ENOUGH = 8;
const OCI_BLOB_CANCEL = 9;

/** One byte of tag, then the ask's own JSON; the cancel, the info, the three icons and `enough` are the tag alone; a blob's cancel, the tag and the channel's number. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "cancel") {
    return Uint8Array.of(CANCEL);
  }
  if (frame === "info") {
    return Uint8Array.of(INFO);
  }
  if (frame === "icon_svg") {
    return Uint8Array.of(ICON_SVG);
  }
  if (frame === "icon_512") {
    return Uint8Array.of(ICON_512);
  }
  if (frame === "icon_64") {
    return Uint8Array.of(ICON_64);
  }
  if (frame === "enough") {
    return Uint8Array.of(ENOUGH);
  }
  if ("oci_blob_cancel" in frame) {
    return channelCancel(OCI_BLOB_CANCEL, frame.oci_blob_cancel);
  }
  if ("oci_manifest" in frame) {
    return tagged(OCI_MANIFEST, manifest.encode(frame.oci_manifest));
  }
  if ("oci_blob" in frame) {
    return tagged(OCI_BLOB, blob.encode(frame.oci_blob));
  }
  return tagged(OCI_PROVE, prove.encode(frame.oci_prove));
}

/**
 * A frame out of its payload: the tag, then the ask's JSON, the
 * channel's number for a blob's cancel, or nothing. A blob's cancel
 * too short to hold a number is the `body` error; a tag that names no
 * variant, `unexpected_tag`.
 */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case OCI_MANIFEST:
      return { oci_manifest: manifest.Request.parse(valueOf(rest)) };
    case OCI_BLOB:
      return { oci_blob: blob.Request.parse(valueOf(rest)) };
    case OCI_PROVE:
      return { oci_prove: prove.Request.parse(valueOf(rest)) };
    case CANCEL:
      return "cancel";
    case INFO:
      return "info";
    case ICON_SVG:
      return "icon_svg";
    case ICON_512:
      return "icon_512";
    case ICON_64:
      return "icon_64";
    case ENOUGH:
      return "enough";
    case OCI_BLOB_CANCEL: {
      const channel = channelOf(bytes);
      if (channel === undefined) {
        throw new DecodeError("body");
      }
      return { oci_blob_cancel: channel };
    }
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}

/**
 * What the request says of cancels (see `wire/cancel.ts`): `cancel`
 * ends its scope, and an `oci_blob` channel has a cancel of its own.
 */
export const CANCELS: Cancels = withChannels(scope(CANCEL), [[OCI_BLOB, OCI_BLOB_CANCEL]]);
