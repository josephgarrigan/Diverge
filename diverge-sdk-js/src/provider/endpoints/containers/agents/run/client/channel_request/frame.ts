// What a client's channel request frame carries for an agent container
// run.

import { DecodeError, valueOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { channelCancel, channelOf, scope, withChannels, type Cancels } from "../../../../../../../wire/cancel.js";
import * as civilization from "../../../../../../../shared/containers/civilization/request/civilization.js";
import * as enqueue from "../../../../../../../shared/containers/enqueue/request/request.js";
import * as exec from "../../../../../../../shared/containers/exec/request/request.js";
import * as postgres from "../../../../../../../shared/containers/postgres/request/postgres.js";
import * as read from "../../../../../../../shared/containers/read/request/request.js";
import * as transfer from "../../../../../../../shared/containers/transfer/request/request.js";
import * as write_path from "../../../../../../../shared/containers/write_path/request/request.js";
import * as open from "../../../../../../../shared/containers/terminal/open/open.js";
import * as session from "../../../../../../../shared/containers/terminal/session.js";

/**
 * What a caller asks a provider for while an agent container runs.
 *
 * A payload leads with one byte saying which, and the rest is that
 * variant's own bytes.
 *
 * | tag | asks for |
 * |-----|----------|
 * | `0` | `cancel`: the run cancelled, the container stopped. The scope's cancel: it needs no room and is acted on where it arrives; its channel is answered with a bare finish, then comes the scope's finish |
 * | `1` | `filetree`: carries nothing; a snapshot of the container's filesystem, then every change, for the channel's life |
 * | `2` | `read`: one file, read out of the container |
 * | `3` | `write`: one file, written into the container; carries no content — the provider opens a channel of its own asking for it |
 * | `4` | `transfer`: one file, copied into another container the caller runs; one answer comes back, never the file |
 * | `5` | `postgres`: the caller's half of a database connection, opened once the caller has taken the provider's half |
 * | `6` | unused |
 * | `7` | `enqueue`: a batch of messages for the agent, in order; answered once with the batch's fate, then the finish |
 * | `8` | unused |
 * | `9` | unused |
 * | `10` | unused: it once carried a feed of values to the program, and is never given to another request |
 * | `11` | `exec`: one command run in the container, its output streamed; `exec_cancel` kills it |
 * | `12` | `terminal_open`: start a terminal the provider holds, answered by its id |
 * | `13` | `terminal_attach`: stream a held terminal's output, its scrollback then live |
 * | `14` | `terminal_stdin`: bytes for a held terminal's stdin: its id as a `u32` big-endian, then the bytes |
 * | `15` | `terminal_resize`: set a held terminal's size |
 * | `16` | `terminal_close`: kill a held terminal's shell |
 * | `17` | unused: it once carried a request to a frontend, which an agent container has none of |
 * | `18` | `civilization`: this end's half of a civilization connection the container's program opened, by the id the provider announced |
 * | `19` | `filetree_cancel`: stop a file tree |
 * | `20` | `read_cancel`: stop a read |
 * | `21` | `exec_cancel`: stop a command: it is killed, as its process group |
 * | `22` | `terminal_detach`: stop following a terminal's output; the session and its shell live on |
 * | `23` | `write_cancel`: stop a write; the file is as it was |
 * | `24` | `transfer_cancel`: stop a transfer; the destination is as it was |
 * | `25` | `memory_usage`: no body; how much memory the container is using, answered once — the count in bytes, `unsupported`, or the error — then the finish. It has no cancel |
 * | `26` | `disk_usage`: no body; how much of its own writable layer the container has written, answered as `memory_usage` is |
 *
 * Every channel cancel, tags `19` to `24`, carries the number of the
 * channel it stops, as this end chose it when it opened that channel:
 * a `u32`, big-endian. It is that channel's cancel, as `wire/cancel.ts`
 * states one: it needs no room and never waits; the provider sends
 * nothing more on the channel named but its finish, and answers the
 * cancel with a bare finish; a cancel naming a channel already
 * finished, or never opened, changes nothing; and a client that lets
 * go of that channel's answer before its finish sends it by itself.
 *
 * The first seven tags are the same in every container scope, in the
 * same order, so a reader of one is a reader of all. All of them but
 * the first reach INTO the container, which is the thing a caller
 * cannot dial: that is why these channels open outward from the
 * client. What comes OUT of the agent — its conversation — is no
 * channel: it rides the scope's own main stream.
 */
export type Frame =
  | "cancel"
  | "filetree"
  | { readonly read: read.Request }
  | { readonly write: write_path.Request }
  | { readonly transfer: transfer.Request }
  | { readonly postgres: postgres.Postgres }
  | { readonly enqueue: enqueue.Request }
  | { readonly exec: exec.Request }
  | { readonly terminal_open: open.Open }
  | { readonly terminal_attach: session.Id }
  | { readonly terminal_stdin: { readonly id: number; readonly bytes: Uint8Array } }
  | { readonly terminal_resize: session.Resize }
  | { readonly terminal_close: session.Id }
  | { readonly civilization: civilization.Civilization }
  | { readonly filetree_cancel: number }
  | { readonly read_cancel: number }
  | { readonly exec_cancel: number }
  | { readonly terminal_detach: number }
  | { readonly write_cancel: number }
  | { readonly transfer_cancel: number }
  | "memory_usage"
  | "disk_usage";

const CANCEL = 0;
const FILETREE = 1;
const READ = 2;
const WRITE = 3;
const TRANSFER = 4;
const POSTGRES = 5;
const ENQUEUE = 7;
const EXEC = 11;
const TERMINAL_OPEN = 12;
const TERMINAL_ATTACH = 13;
const TERMINAL_STDIN = 14;
const TERMINAL_RESIZE = 15;
const TERMINAL_CLOSE = 16;
const CIVILIZATION = 18;
const FILETREE_CANCEL = 19;
const READ_CANCEL = 20;
const EXEC_CANCEL = 21;
const TERMINAL_DETACH = 22;
const WRITE_CANCEL = 23;
const TRANSFER_CANCEL = 24;
const MEMORY_USAGE = 25;
const DISK_USAGE = 26;

/**
 * What the request says of cancels (see `wire/cancel.ts`): `cancel`
 * ends its scope, and each of these channels is stopped by a cancel of
 * its own — a write, a transfer, a file tree, a read, a command, and a
 * terminal's output, opened or attached.
 */
export const CANCELS: Cancels = withChannels(scope(CANCEL), [
  [WRITE, WRITE_CANCEL],
  [TRANSFER, TRANSFER_CANCEL],
  [FILETREE, FILETREE_CANCEL],
  [READ, READ_CANCEL],
  [EXEC, EXEC_CANCEL],
  [TERMINAL_OPEN, TERMINAL_DETACH],
  [TERMINAL_ATTACH, TERMINAL_DETACH],
]);

/** One byte of tag, then the variant's own bytes: JSON, a connection id's four bytes, a stdin's id and bytes, a cancelled channel's number, or nothing. */
export function encode(frame: Frame): Uint8Array {
  switch (frame) {
    case "cancel":
      return Uint8Array.of(CANCEL);
    case "filetree":
      return Uint8Array.of(FILETREE);
    case "memory_usage":
      return Uint8Array.of(MEMORY_USAGE);
    case "disk_usage":
      return Uint8Array.of(DISK_USAGE);
  }
  if ("read" in frame) return tagged(READ, read.encode(frame.read));
  if ("write" in frame) return tagged(WRITE, write_path.encode(frame.write));
  if ("transfer" in frame) return tagged(TRANSFER, transfer.encode(frame.transfer));
  if ("postgres" in frame) return tagged(POSTGRES, postgres.encode(frame.postgres));
  if ("enqueue" in frame) return tagged(ENQUEUE, enqueue.encode(frame.enqueue));
  if ("exec" in frame) return tagged(EXEC, exec.encode(frame.exec));
  if ("terminal_open" in frame) return tagged(TERMINAL_OPEN, open.encode(frame.terminal_open));
  if ("terminal_attach" in frame) return tagged(TERMINAL_ATTACH, json(session.Id, frame.terminal_attach));
  if ("terminal_stdin" in frame) return tagged(TERMINAL_STDIN, session.encodeStdin(frame.terminal_stdin));
  if ("terminal_resize" in frame) return tagged(TERMINAL_RESIZE, json(session.Resize, frame.terminal_resize));
  if ("terminal_close" in frame) return tagged(TERMINAL_CLOSE, json(session.Id, frame.terminal_close));
  if ("civilization" in frame) return tagged(CIVILIZATION, civilization.encode(frame.civilization));
  if ("filetree_cancel" in frame) return channelCancel(FILETREE_CANCEL, frame.filetree_cancel);
  if ("read_cancel" in frame) return channelCancel(READ_CANCEL, frame.read_cancel);
  if ("exec_cancel" in frame) return channelCancel(EXEC_CANCEL, frame.exec_cancel);
  if ("terminal_detach" in frame) return channelCancel(TERMINAL_DETACH, frame.terminal_detach);
  if ("write_cancel" in frame) return channelCancel(WRITE_CANCEL, frame.write_cancel);
  return channelCancel(TRANSFER_CANCEL, frame.transfer_cancel);
}

/** A channel cancel's number; one too short to hold it is the `body` error. */
function cancelled(bytes: Uint8Array): number {
  const channel = channelOf(bytes);
  if (channel === undefined) {
    throw new DecodeError("body");
  }
  return channel;
}

/** The frame out of its payload; a tag that names no variant is the `unexpected_tag` error, a body that will not read the `body` error or the body's own. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case CANCEL:
      return "cancel";
    case FILETREE:
      return "filetree";
    case READ:
      return { read: read.decode(rest) };
    case WRITE:
      return { write: write_path.decode(rest) };
    case TRANSFER:
      return { transfer: transfer.decode(rest) };
    case POSTGRES:
      return { postgres: postgres.decode(rest) };
    case ENQUEUE:
      return { enqueue: enqueue.decode(rest) };
    case EXEC:
      return { exec: exec.decode(rest) };
    case TERMINAL_OPEN:
      return { terminal_open: open.decode(rest) };
    case TERMINAL_ATTACH:
      return { terminal_attach: session.Id.parse(valueOf(rest)) };
    case TERMINAL_STDIN:
      return { terminal_stdin: session.decodeStdin(rest) };
    case TERMINAL_RESIZE:
      return { terminal_resize: session.Resize.parse(valueOf(rest)) };
    case TERMINAL_CLOSE:
      return { terminal_close: session.Id.parse(valueOf(rest)) };
    case CIVILIZATION:
      return { civilization: civilization.decode(rest) };
    case FILETREE_CANCEL:
      return { filetree_cancel: cancelled(bytes) };
    case READ_CANCEL:
      return { read_cancel: cancelled(bytes) };
    case EXEC_CANCEL:
      return { exec_cancel: cancelled(bytes) };
    case TERMINAL_DETACH:
      return { terminal_detach: cancelled(bytes) };
    case WRITE_CANCEL:
      return { write_cancel: cancelled(bytes) };
    case TRANSFER_CANCEL:
      return { transfer_cancel: cancelled(bytes) };
    case MEMORY_USAGE:
      return "memory_usage";
    case DISK_USAGE:
      return "disk_usage";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
