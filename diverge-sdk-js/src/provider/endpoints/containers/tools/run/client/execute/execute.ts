// Starting a tool container.

import { decodeServerFrame } from "../../../../../../../wire/frame/server.js";
import type { Handle, Scope } from "../../../../../../../wire/client/index.js";
import type { Answerers } from "../../../../../../../provider/client/answerers.js";
import { encoded, of, Scoped, Writes, type Ask, type Encoders } from "../../../../client/index.js";
import { serve } from "../../../../client/serve.js";
import type { Id } from "../../server/response/id.js";
import type { VolumeFuseServed } from "../../../../../../../shared/containers/response/volume_fuse_served.js";
import type { VolumeHeld } from "../../../../../../../shared/containers/response/volume_held.js";
import type { VolumeMode } from "../../../../../../../shared/containers/response/volume_mode.js";
import type { VolumeMountUnsupported } from "../../../../../../../shared/containers/response/volume_mount_unsupported.js";
import type { VolumeMounted } from "../../../../../../../shared/containers/response/volume_mounted.js";
import type { Error as ProviderError } from "../../../../../../../shared/error.js";
import * as channel_request from "../channel_request/frame.js";
import * as write_bytes from "../channel_response/write_bytes/frame.js";
import * as request from "../request/frame.js";
import * as server_channel_request from "../../server/channel_request/frame.js";
import * as response from "../../server/response/frame.js";
import { ExecuteHandle } from "./execute_handle.js";
import { ExecuteStream } from "./execute_stream.js";

/** Why a run never started. */
export type ExecuteErrorKind =
  | "send"
  | "request"
  | "closed"
  | "frame"
  | "unanswered"
  | "misrouted"
  | "response"
  | "volume_held"
  | "volume_mounted"
  | "volume_fuse_served"
  | "volume_mount_unsupported"
  | "volume_mode"
  | "unsupported"
  | "proof_failed"
  | "provider";

/** The refusal a volume's refusing kind carries. */
export type VolumeRefusal = VolumeHeld | VolumeMounted | VolumeFuseServed | VolumeMountUnsupported | VolumeMode;

/**
 * A run that never started.
 *
 * Seven kinds are this end's view of something going wrong: the
 * request never went out, or would not serialize; the connection
 * ended before anything came back; what came back was not a frame;
 * the scope finished without an answer — the provider could not serve
 * the run at all; a frame that does not belong on the main stream; or
 * a response frame that did not parse. The last eight are the provider
 * saying so itself, the only ones that mean the exchange worked: a
 * volume the request named is held, mounted, FUSE served, of a mode
 * the provider does not mount, or not in the mode its mount names —
 * carried as `refusal`, and nothing was fetched or deployed; the
 * provider runs no containers; the caller did not prove it holds the
 * image it supplied; or the provider could not run the container, its
 * error carried as `error`.
 */
export class ExecuteError extends globalThis.Error {
  /** Which. */
  readonly kind: ExecuteErrorKind;
  /** The volume's refusal, on the five `volume_` kinds. */
  readonly refusal: VolumeRefusal | undefined;
  /** The provider's error, on `provider`. */
  readonly error: ProviderError | undefined;

  constructor(kind: ExecuteErrorKind, options: { readonly cause?: unknown; readonly refusal?: VolumeRefusal; readonly error?: ProviderError } = {}) {
    super(`the tool container run did not start: ${kind}`, options.cause === undefined ? undefined : { cause: options.cause });
    this.name = "ExecuteError";
    this.kind = kind;
    this.refusal = options.refusal;
    this.error = options.error;
  }
}

/** This family's server-opened ask, read into the one owned form. */
function decodeAsk(payload: Uint8Array): Ask | undefined {
  try {
    return of(server_channel_request.decode(payload));
  } catch {
    return undefined;
  }
}

/** This family's frames, for the shared answers. */
const ENCODERS: Encoders = {
  daemon_half: (connectionId) => encoded(channel_request.encode, { daemon: { connection_id: connectionId } }),
  postgres_half: (connectionId) => encoded(channel_request.encode, { postgres: { connection_id: connectionId } }),
  write_body: (piece) => encoded(write_bytes.encode, { body: piece }),
  write_error: (error) => encoded(write_bytes.encode, { error }),
};

/** The cancel, sent for a run this end cannot hold. */
async function cancel(handle: Handle, scope: number): Promise<void> {
  try {
    const channel = await handle.sendChannelRequest(scope, channel_request.encode("cancel"));
    channel.responseReceiver.disarm();
  } catch {
    // Nothing more to do: the connection's end stops it all the same.
  }
}

/**
 * Run a tool container, and hold it.
 *
 * The request goes out, and at once a task starts that reads every
 * channel the provider opens on the scope and answers it through
 * `answerers`; then the main stream's first frame decides — the
 * container's id, or the provider's refusal or error, or a finish with
 * nothing before it, which is the provider that could not serve the
 * run at all — and the `ExecuteHandle` and `ExecuteStream` a caller
 * keeps are made.
 *
 * The serving task starts before the first frame is read: the
 * provider asks before it answers — the image's manifest and blobs,
 * the container's registration, its permissions held, and the FUSE
 * mounts' first reads are all channels it opens on the scope before it
 * sends the id.
 *
 * The id names the container to anything outside; the handle is the
 * scope, every channel a caller may open into the container a method
 * on it. The main stream carries the container's activity after the
 * id, which the `ExecuteStream` hands out until the run ends — the
 * end `ExecuteHandle.ended` reports. Dropping the handle ends
 * nothing; letting go of the stream before its finish cancels the
 * run. A first response that does not parse is cancelled at once:
 * a caller that cannot read the id cannot name the container either.
 */
export async function execute(handle: Handle, frame: request.Frame, answerers: Answerers): Promise<[Id, ExecuteHandle, ExecuteStream]> {
  let payload: Uint8Array;
  try {
    payload = request.encode(frame);
  } catch (cause) {
    throw new ExecuteError("request", { cause });
  }
  let scope: Scope;
  try {
    scope = await handle.sendRequest(payload);
  } catch (cause) {
    throw new ExecuteError("send", { cause });
  }
  // Served from here on: the provider's asks precede its id, and the
  // registration among them is answered by this end.
  const writes = new Writes();
  void serve(scope.requestReceiver, handle, scope.scope, frame.image, writes, answerers, decodeAsk, ENCODERS);
  const bytes = await scope.responseReceiver.next();
  if (bytes === undefined) {
    throw new ExecuteError("closed");
  }
  let envelope;
  try {
    envelope = decodeServerFrame(bytes);
  } catch (cause) {
    throw new ExecuteError("frame", { cause });
  }
  switch (envelope.kind) {
    case "response":
      break;
    case "response_finish":
      throw new ExecuteError("unanswered");
    default:
      throw new ExecuteError("misrouted");
  }
  let answer: response.Frame;
  try {
    answer = response.decode(envelope.payload);
  } catch (cause) {
    await cancel(handle, scope.scope);
    throw new ExecuteError("response", { cause });
  }
  switch (answer) {
    case "unsupported":
      throw new ExecuteError("unsupported");
    case "proof_failed":
      throw new ExecuteError("proof_failed");
    // The proxy speaks only after the id; either word first is a
    // provider out of order, which is a frame this end cannot place.
    case "active":
    case "inactive":
      throw new ExecuteError("misrouted");
  }
  if ("volume_held" in answer) throw new ExecuteError("volume_held", { refusal: answer.volume_held });
  if ("volume_mounted" in answer) throw new ExecuteError("volume_mounted", { refusal: answer.volume_mounted });
  if ("volume_fuse_served" in answer) throw new ExecuteError("volume_fuse_served", { refusal: answer.volume_fuse_served });
  if ("volume_mount_unsupported" in answer) throw new ExecuteError("volume_mount_unsupported", { refusal: answer.volume_mount_unsupported });
  if ("volume_mode" in answer) throw new ExecuteError("volume_mode", { refusal: answer.volume_mode });
  if ("error" in answer) throw new ExecuteError("provider", { error: answer.error });
  const scoped = new Scoped(handle, scope.scope, writes, scope.responseReceiver);
  return [answer.id, new ExecuteHandle(scoped), new ExecuteStream(scoped)];
}
