// Starting an agent container.

import { decodeServerFrame } from "../../../../../../../wire/frame/server.js";
import type { Handle } from "../../../../../../../wire/client/handle.js";
import type { Scope } from "../../../../../../../wire/client/scope.js";
import type { Answerers } from "../../../../../../../provider/client/answerers.js";
import type { Id } from "../../../../../../../shared/containers/response/id.js";
import type { Error as Refusal } from "../../../../../../../shared/error.js";
import { of, type Ask } from "../../../../client/ask.js";
import { encoded, type Encoders } from "../../../../client/encoders.js";
import { Scoped } from "../../../../client/scoped.js";
import { serve } from "../../../../client/serve.js";
import { Writes } from "../../../../client/writes.js";
import * as channel_request from "../channel_request/frame.js";
import * as write_bytes from "../channel_response/write_bytes/frame.js";
import * as request from "../request/frame.js";
import * as response from "../../server/response/frame.js";
import * as asked from "../../server/channel_request/frame.js";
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
  | "unsupported"
  | "proof_failed"
  | "provider";

/**
 * A run that never started.
 *
 * Seven kinds are this end's view of something going wrong: the
 * request never went out, or would not encode; the connection ended
 * before anything came back; what came back was not a frame; the
 * scope finished without an answer — the provider could not serve the
 * run at all; a frame that does not belong on the main stream; or a
 * response that did not parse. The last three are the provider saying
 * so itself, and they are the only ones that mean the exchange worked:
 * the provider runs no containers;
 * the caller did not prove it holds the image it supplied; or the
 * provider could not run the container, its error in `refusal`.
 * Nothing was fetched and nothing was deployed on any refusal.
 */
export class ExecuteError extends Error {
  /** Which. */
  readonly kind: ExecuteErrorKind;
  /** The provider's error, on `provider`. */
  readonly refusal: Refusal | undefined;

  constructor(kind: ExecuteErrorKind, options: { readonly cause?: unknown; readonly refusal?: Refusal } = {}) {
    super(`the agent run did not start: ${kind}`, options.cause === undefined ? undefined : { cause: options.cause });
    this.name = "ExecuteError";
    this.kind = kind;
    this.refusal = options.refusal;
  }
}

/** This family's server-opened ask, read into the one owned form; `undefined` for one that will not read. */
function decodeAsk(payload: Uint8Array): Ask | undefined {
  try {
    return of(asked.decode(payload));
  } catch {
    return undefined;
  }
}

/** This family's frames, for the shared answers. */
const ENCODERS: Encoders = {
  civilization_half: (connection_id) => encoded(channel_request.encode, { civilization: { connection_id } }),
  postgres_half: (connection_id) => encoded(channel_request.encode, { postgres: { connection_id } }),
  write_body: (body) => encoded(write_bytes.encode, { body }),
  write_error: (error) => encoded(write_bytes.encode, { error }),
};

/** The cancel, sent for a run this end cannot hold. */
async function cancel(handle: Handle, scope: number): Promise<void> {
  try {
    const channel = await handle.sendChannelRequest(scope, channel_request.encode("cancel"));
    channel.responseReceiver.disarm();
  } catch {
    // Nothing to tell: the run is being given up either way.
  }
}

/**
 * Run an agent container, and hold it: the container's id, the
 * `ExecuteHandle` every channel into it is opened on, and the
 * `ExecuteStream` of the agent's conversation, in that order.
 *
 * The request goes out, and at once the serving loop starts, reading
 * every channel the provider opens on the scope and answering it
 * through `answerers`; then the main stream's first frame decides —
 * the container's id, the provider's refusal or error, or a finish
 * with nothing before it, which is the provider that could not serve
 * the run at all.
 *
 * The serving starts before the first frame is read: the provider asks before
 * it answers — the image's manifest and blobs, the container's registration are
 * all channels it opens before it sends the id. A run that read the id first
 * would wait for an id the provider is waiting on it to earn. A refusal ends
 * the serving with the scope.
 *
 * A first response that cannot be read is a run this end cannot name:
 * the run is cancelled rather than left to the connection's end.
 * Forgetting the handle ends nothing; letting go of the stream before
 * the run's finish cancels the run.
 */
export async function execute(handle: Handle, frame: request.Frame, answerers: Answerers): Promise<readonly [Id, ExecuteHandle, ExecuteStream]> {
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
  if (typeof answer === "string") {
    switch (answer) {
      case "unsupported":
        throw new ExecuteError("unsupported");
      case "proof_failed":
        throw new ExecuteError("proof_failed");
      default:
        // The agent speaks only after the id, and no loop runs before
        // it: a word first is a provider out of order.
        throw new ExecuteError("misrouted");
    }
  }
  if ("chunk" in answer) throw new ExecuteError("misrouted");
  if ("error" in answer) throw new ExecuteError("provider", { refusal: answer.error });
  const scoped = new Scoped(handle, scope.scope, writes, scope.responseReceiver);
  return [answer.id, new ExecuteHandle(scoped), new ExecuteStream(scoped)];
}
