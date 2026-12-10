// What a server's channel request frame carries for a tool container
// run.

import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as daemon from "../../../../../../../shared/containers/daemon/request/daemon.js";
import * as fuse_read from "../../../../../../../shared/containers/fuse/read/request/request.js";
import * as fuse_rename from "../../../../../../../shared/containers/fuse/rename/request/request.js";
import * as fuse_setattr from "../../../../../../../shared/containers/fuse/setattr/request/request.js";
import * as target from "../../../../../../../shared/containers/fuse/target.js";
import * as fuse_truncate from "../../../../../../../shared/containers/fuse/truncate/request/request.js";
import * as fuse_write from "../../../../../../../shared/containers/fuse/write/request/request.js";
import * as blob from "../../../../../../../shared/containers/oci/blob/request/request.js";
import * as has from "../../../../../../../shared/containers/oci/has/request/request.js";
import * as manifest from "../../../../../../../shared/containers/oci/manifest/request/request.js";
import * as prove from "../../../../../../../shared/containers/oci/prove/request/request.js";
import * as connect from "../../../../../../../shared/containers/postgres/request/connect.js";
import * as registration from "../../../../../../../shared/containers/registration/request/request.js";
import * as write_bytes from "../../../../../../../shared/containers/write_bytes/request/request.js";

/**
 * What a provider asks a caller for while a tool container runs. A
 * payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `oci_manifest`: a manifest of the run's image, by digest |
 * | `1` | `oci_blob`: a blob of the run's image, by digest |
 * | `2` | `oci_has`: whether the caller holds an image, and under what name |
 * | `3` | `write`: the content of a write the caller started, by its id |
 * | `4` | `postgres`: a database connection the container opened, by the id the provider minted and the scope the container's driver dialled, which the caller takes from here |
 * | `5` | `daemon`: a daemon connection the container's program opened |
 * | `6`–`14` | `fuse_read`, `fuse_write`, `fuse_list`, `fuse_remove`, `fuse_rename`, `fuse_mkdir`, `fuse_stat`, `fuse_truncate`, `fuse_setattr`: the files the caller mounted live |
 * | `15` | `registration`: the container's registration, its permissions to hold |
 * | `16` | `oci_prove`: the proof that the caller holds the image |
 *
 * Seventeen. Six are the provider's own asks and the rest are the
 * CONTAINER's, relayed. No tool call outward: a tool container makes
 * none; and no dependencies in the registration, which a tool
 * container never declares.
 */
export type Frame =
  | { readonly oci_manifest: manifest.Request }
  | { readonly oci_blob: blob.Request }
  | { readonly oci_has: has.Request }
  | { readonly write: write_bytes.Request }
  | { readonly postgres: connect.Connect }
  | { readonly daemon: daemon.Daemon }
  | { readonly fuse_read: fuse_read.Request }
  | { readonly fuse_write: fuse_write.Request }
  | { readonly fuse_list: target.Target }
  | { readonly fuse_remove: target.Target }
  | { readonly fuse_rename: fuse_rename.Request }
  | { readonly fuse_mkdir: target.Target }
  | { readonly fuse_stat: target.Target }
  | { readonly fuse_truncate: fuse_truncate.Request }
  | { readonly fuse_setattr: fuse_setattr.Request }
  | { readonly registration: registration.Request }
  | { readonly oci_prove: prove.Request };

const OCI_MANIFEST = 0;
const OCI_BLOB = 1;
const OCI_HAS = 2;
const WRITE = 3;
const POSTGRES = 4;
const DAEMON = 5;
const FUSE_READ = 6;
const FUSE_WRITE = 7;
const FUSE_LIST = 8;
const FUSE_REMOVE = 9;
const FUSE_RENAME = 10;
const FUSE_MKDIR = 11;
const FUSE_STAT = 12;
const FUSE_TRUNCATE = 13;
const FUSE_SETATTR = 14;
const REGISTRATION = 15;
const OCI_PROVE = 16;

/** One byte of tag, then the ask's own bytes: JSON for the OCI asks and the registration, the fixed layouts of the rest. */
export function encode(frame: Frame): Uint8Array {
  if ("oci_manifest" in frame) return tagged(OCI_MANIFEST, manifest.encode(frame.oci_manifest));
  if ("oci_blob" in frame) return tagged(OCI_BLOB, blob.encode(frame.oci_blob));
  if ("oci_has" in frame) return tagged(OCI_HAS, has.encode(frame.oci_has));
  if ("write" in frame) return tagged(WRITE, write_bytes.encode(frame.write));
  if ("postgres" in frame) return tagged(POSTGRES, connect.encodeConnect(frame.postgres));
  if ("daemon" in frame) return tagged(DAEMON, daemon.encode(frame.daemon));
  if ("fuse_read" in frame) return tagged(FUSE_READ, fuse_read.encode(frame.fuse_read));
  if ("fuse_write" in frame) return tagged(FUSE_WRITE, fuse_write.encode(frame.fuse_write));
  if ("fuse_list" in frame) return tagged(FUSE_LIST, target.encode(frame.fuse_list));
  if ("fuse_remove" in frame) return tagged(FUSE_REMOVE, target.encode(frame.fuse_remove));
  if ("fuse_rename" in frame) return tagged(FUSE_RENAME, fuse_rename.encode(frame.fuse_rename));
  if ("fuse_mkdir" in frame) return tagged(FUSE_MKDIR, target.encode(frame.fuse_mkdir));
  if ("fuse_stat" in frame) return tagged(FUSE_STAT, target.encode(frame.fuse_stat));
  if ("fuse_truncate" in frame) return tagged(FUSE_TRUNCATE, fuse_truncate.encode(frame.fuse_truncate));
  if ("fuse_setattr" in frame) return tagged(FUSE_SETATTR, fuse_setattr.encode(frame.fuse_setattr));
  if ("registration" in frame) return tagged(REGISTRATION, registration.encode(frame.registration));
  return tagged(OCI_PROVE, prove.encode(frame.oci_prove));
}

/** The body parsed by `parse`, a failure the `body` `DecodeError`. */
function body<T>(parse: () => T): T {
  try {
    return parse();
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
}

/** The ask out of its payload: an empty one, a tag that is none of these, or a body that does not read is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case OCI_MANIFEST:
      return { oci_manifest: body(() => manifest.Request.parse(jsonOf(rest))) };
    case OCI_BLOB:
      return { oci_blob: body(() => blob.Request.parse(jsonOf(rest))) };
    case OCI_HAS:
      return { oci_has: body(() => has.decode(rest)) };
    case WRITE:
      return { write: body(() => write_bytes.decode(rest)) };
    case POSTGRES:
      return { postgres: body(() => connect.decodeConnect(rest)) };
    case DAEMON:
      return { daemon: body(() => daemon.decode(rest)) };
    case FUSE_READ:
      return { fuse_read: body(() => fuse_read.decode(rest)) };
    case FUSE_WRITE:
      return { fuse_write: body(() => fuse_write.decode(rest)) };
    case FUSE_LIST:
      return { fuse_list: body(() => target.decode(rest)) };
    case FUSE_REMOVE:
      return { fuse_remove: body(() => target.decode(rest)) };
    case FUSE_RENAME:
      return { fuse_rename: body(() => fuse_rename.decode(rest)) };
    case FUSE_MKDIR:
      return { fuse_mkdir: body(() => target.decode(rest)) };
    case FUSE_STAT:
      return { fuse_stat: body(() => target.decode(rest)) };
    case FUSE_TRUNCATE:
      return { fuse_truncate: body(() => fuse_truncate.decode(rest)) };
    case FUSE_SETATTR:
      return { fuse_setattr: body(() => fuse_setattr.decode(rest)) };
    case REGISTRATION:
      return { registration: body(() => registration.decode(rest)) };
    case OCI_PROVE:
      return { oci_prove: body(() => prove.Request.parse(jsonOf(rest))) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
