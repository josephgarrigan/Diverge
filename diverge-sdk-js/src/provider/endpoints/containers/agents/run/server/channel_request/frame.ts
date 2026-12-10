// What a server's channel request frame carries for an agent container
// run.

import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { tagged } from "../../../../../../../wire/encode.js";
import * as daemon from "../../../../../../../shared/containers/daemon/request/daemon.js";
import * as fuse_read from "../../../../../../../shared/containers/fuse/read/request/request.js";
import * as fuse_rename from "../../../../../../../shared/containers/fuse/rename/request/request.js";
import * as fuse_setattr from "../../../../../../../shared/containers/fuse/setattr/request/request.js";
import * as fuse_truncate from "../../../../../../../shared/containers/fuse/truncate/request/request.js";
import * as fuse_write from "../../../../../../../shared/containers/fuse/write/request/request.js";
import * as target from "../../../../../../../shared/containers/fuse/target.js";
import * as oci_blob from "../../../../../../../shared/containers/oci/blob/request/request.js";
import * as oci_has from "../../../../../../../shared/containers/oci/has/request/request.js";
import * as oci_manifest from "../../../../../../../shared/containers/oci/manifest/request/request.js";
import * as oci_prove from "../../../../../../../shared/containers/oci/prove/request/request.js";
import * as connect from "../../../../../../../shared/containers/postgres/request/connect.js";
import * as registration from "../../../../../../../shared/containers/registration/request/request.js";
import * as write_bytes from "../../../../../../../shared/containers/write_bytes/request/request.js";
import * as call_tool from "../../../../../../../shared/mcp/call_tool/request/request.js";
import * as list_resources from "../../../../../../../shared/mcp/list_resources/request/request.js";
import * as list_tools from "../../../../../../../shared/mcp/list_tools/request/request.js";
import * as notifications from "../../../../../../../shared/mcp/notifications/request/request.js";
import * as read_resource from "../../../../../../../shared/mcp/read_resource/request/request.js";

/**
 * What a provider asks a caller for while an agent container runs.
 *
 * A payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `oci_manifest`: a manifest of the run's image, by digest, opened by the container runtime's appetite when the provider takes the image from the caller |
 * | `1` | `oci_blob`: a blob of the run's image, by digest: the other half of a pull |
 * | `2` | `oci_has`: whether the caller holds an image, and under what name; carries the run's own image, before anything of it is asked |
 * | `3` | `registration`: deploy the dependencies the container declared, and hold it to the permissions it declared; opened once, before the id, answered once |
 * | `4` | `write`: the content for a write the caller started, sent as responses on this channel |
 * | `5` | `postgres`: the provider's half of a database connection the container opened, by the id the provider minted and the scope the container's driver dialled, which the caller takes from here; the caller opens the other half, or declines |
 * | `6` | `mcp_list_tools`: what tools the caller's servers have — the container asking OUTWARD |
 * | `7` | `mcp_list_resources`: what resources they have |
 * | `8` | `mcp_call_tool`: run one of their tools |
 * | `9` | `mcp_read_resource`: read one of their resources |
 * | `10` | `mcp_notifications`: everything they say on their own account |
 * | `11` | `fuse_read`: a piece of a file the caller mounted live: every `read(2)` of it |
 * | `12` | `fuse_write`: a piece written in place: every `write(2)` |
 * | `13` | `fuse_list`: a directory of a tree the caller mounted live, listed |
 * | `14` | `fuse_remove`: a file or an empty directory of such a tree, removed |
 * | `15` | `fuse_rename`: an entry renamed within such a tree |
 * | `16` | `fuse_mkdir`: a directory made in such a tree |
 * | `17` | `fuse_stat`: what an entry mounted live is: kind, size, mode, owner, group and times, in fifty-seven bytes |
 * | `18` | `fuse_truncate`: a file mounted live set to a length |
 * | `19` | `fuse_setattr`: some attributes of an entry mounted live set: every `chmod(2)`, `chown(2)` and `utimensat(2)` |
 * | `20` | `oci_prove`: the proof that the caller holds the image it supplied, the nonce check; opened last, once, whenever the provider took the image from the caller; one frame of 32 bytes, or the empty finish for not held |
 * | `21` | `daemon`: a daemon connection the program opened, by the id the provider minted; what comes back is everything the daemon says |
 *
 * Twenty-two. Six are the provider's own asks and the rest are the
 * CONTAINER's, relayed: its database connections, its tool calls
 * outward to the caller's MCP servers, the files the caller mounted
 * live, and its daemon connection. The OCI, registration and MCP
 * bodies are JSON; a write's and a daemon connection's id four bytes,
 * big-endian; a database connection's id the same four, then its
 * scope's one byte; the FUSE asks the FUSE vocabulary's own bytes.
 */
export type Frame =
  | { readonly oci_manifest: oci_manifest.Request }
  | { readonly oci_blob: oci_blob.Request }
  | { readonly oci_has: oci_has.Request }
  | { readonly registration: registration.Request }
  | { readonly write: write_bytes.Request }
  | { readonly postgres: connect.Connect }
  | { readonly mcp_list_tools: list_tools.Request }
  | { readonly mcp_list_resources: list_resources.Request }
  | { readonly mcp_call_tool: call_tool.Request }
  | { readonly mcp_read_resource: read_resource.Request }
  | { readonly mcp_notifications: notifications.Request }
  | { readonly fuse_read: fuse_read.Request }
  | { readonly fuse_write: fuse_write.Request }
  | { readonly fuse_list: target.Target }
  | { readonly fuse_remove: target.Target }
  | { readonly fuse_rename: fuse_rename.Request }
  | { readonly fuse_mkdir: target.Target }
  | { readonly fuse_stat: target.Target }
  | { readonly fuse_truncate: fuse_truncate.Request }
  | { readonly fuse_setattr: fuse_setattr.Request }
  | { readonly oci_prove: oci_prove.Request }
  | { readonly daemon: daemon.Daemon };

const OCI_MANIFEST = 0;
const OCI_BLOB = 1;
const OCI_HAS = 2;
const REGISTRATION = 3;
const WRITE = 4;
const POSTGRES = 5;
const MCP_LIST_TOOLS = 6;
const MCP_LIST_RESOURCES = 7;
const MCP_CALL_TOOL = 8;
const MCP_READ_RESOURCE = 9;
const MCP_NOTIFICATIONS = 10;
const FUSE_READ = 11;
const FUSE_WRITE = 12;
const FUSE_LIST = 13;
const FUSE_REMOVE = 14;
const FUSE_RENAME = 15;
const FUSE_MKDIR = 16;
const FUSE_STAT = 17;
const FUSE_TRUNCATE = 18;
const FUSE_SETATTR = 19;
const OCI_PROVE = 20;
const DAEMON = 21;

/** One byte of tag, then the ask's own bytes. A FUSE id or path too long for its prefix throws the FUSE vocabulary's error. */
export function encode(frame: Frame): Uint8Array {
  if ("oci_manifest" in frame) return tagged(OCI_MANIFEST, oci_manifest.encode(frame.oci_manifest));
  if ("oci_blob" in frame) return tagged(OCI_BLOB, oci_blob.encode(frame.oci_blob));
  if ("oci_has" in frame) return tagged(OCI_HAS, oci_has.encode(frame.oci_has));
  if ("registration" in frame) return tagged(REGISTRATION, registration.encode(frame.registration));
  if ("write" in frame) return tagged(WRITE, write_bytes.encode(frame.write));
  if ("postgres" in frame) return tagged(POSTGRES, connect.encodeConnect(frame.postgres));
  if ("mcp_list_tools" in frame) return tagged(MCP_LIST_TOOLS, list_tools.encode(frame.mcp_list_tools));
  if ("mcp_list_resources" in frame) return tagged(MCP_LIST_RESOURCES, list_resources.encode(frame.mcp_list_resources));
  if ("mcp_call_tool" in frame) return tagged(MCP_CALL_TOOL, call_tool.encode(frame.mcp_call_tool));
  if ("mcp_read_resource" in frame) return tagged(MCP_READ_RESOURCE, read_resource.encode(frame.mcp_read_resource));
  if ("mcp_notifications" in frame) return tagged(MCP_NOTIFICATIONS, notifications.encode(frame.mcp_notifications));
  if ("fuse_read" in frame) return tagged(FUSE_READ, fuse_read.encode(frame.fuse_read));
  if ("fuse_write" in frame) return tagged(FUSE_WRITE, fuse_write.encode(frame.fuse_write));
  if ("fuse_list" in frame) return tagged(FUSE_LIST, target.encode(frame.fuse_list));
  if ("fuse_remove" in frame) return tagged(FUSE_REMOVE, target.encode(frame.fuse_remove));
  if ("fuse_rename" in frame) return tagged(FUSE_RENAME, fuse_rename.encode(frame.fuse_rename));
  if ("fuse_mkdir" in frame) return tagged(FUSE_MKDIR, target.encode(frame.fuse_mkdir));
  if ("fuse_stat" in frame) return tagged(FUSE_STAT, target.encode(frame.fuse_stat));
  if ("fuse_truncate" in frame) return tagged(FUSE_TRUNCATE, fuse_truncate.encode(frame.fuse_truncate));
  if ("fuse_setattr" in frame) return tagged(FUSE_SETATTR, fuse_setattr.encode(frame.fuse_setattr));
  if ("oci_prove" in frame) return tagged(OCI_PROVE, oci_prove.encode(frame.oci_prove));
  return tagged(DAEMON, daemon.encode(frame.daemon));
}

/** The frame out of its payload; a tag that names no ask is the `unexpected_tag` error, a body that will not read its own error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case OCI_MANIFEST:
      return { oci_manifest: oci_manifest.Request.parse(jsonOf(rest)) };
    case OCI_BLOB:
      return { oci_blob: oci_blob.Request.parse(jsonOf(rest)) };
    case OCI_HAS:
      return { oci_has: oci_has.decode(rest) };
    case REGISTRATION:
      return { registration: registration.decode(rest) };
    case WRITE:
      return { write: write_bytes.decode(rest) };
    case POSTGRES:
      return { postgres: connect.decodeConnect(rest) };
    case MCP_LIST_TOOLS:
      return { mcp_list_tools: list_tools.decode(rest) };
    case MCP_LIST_RESOURCES:
      return { mcp_list_resources: list_resources.decode(rest) };
    case MCP_CALL_TOOL:
      return { mcp_call_tool: call_tool.decode(rest) };
    case MCP_READ_RESOURCE:
      return { mcp_read_resource: read_resource.decode(rest) };
    case MCP_NOTIFICATIONS:
      return { mcp_notifications: notifications.decode(rest) };
    case FUSE_READ:
      return { fuse_read: fuse_read.decode(rest) };
    case FUSE_WRITE:
      return { fuse_write: fuse_write.decode(rest) };
    case FUSE_LIST:
      return { fuse_list: target.decode(rest) };
    case FUSE_REMOVE:
      return { fuse_remove: target.decode(rest) };
    case FUSE_RENAME:
      return { fuse_rename: fuse_rename.decode(rest) };
    case FUSE_MKDIR:
      return { fuse_mkdir: target.decode(rest) };
    case FUSE_STAT:
      return { fuse_stat: target.decode(rest) };
    case FUSE_TRUNCATE:
      return { fuse_truncate: fuse_truncate.decode(rest) };
    case FUSE_SETATTR:
      return { fuse_setattr: fuse_setattr.decode(rest) };
    case OCI_PROVE:
      return { oci_prove: oci_prove.Request.parse(jsonOf(rest)) };
    case DAEMON:
      return { daemon: daemon.decode(rest) };
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
