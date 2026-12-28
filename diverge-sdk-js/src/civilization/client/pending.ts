// One answer that may be waited for, or cancelled.

import type { Decode, Encode } from "../../wire/index.js";
import { decodeServerFrame } from "../../wire/frame/server.js";
import type { Handle, Scope } from "../../wire/client/index.js";
import { Cancel } from "./cancel.js";
import { OneShotError } from "./error.js";
import { open } from "./one_shot.js";

/**
 * An answer not yet come: a message sent and not yet taken, say.
 * `wait` reads it, or the finish with none before it; `cancel` ends
 * the scope where the cancel arrives. Nothing is sent on a cancelled
 * scope but its finish, so a cancel says nothing of whether the
 * message had been taken: an answer the civilization sent before the cancel
 * arrived is still read by `wait`, and none comes after it.
 */
export class Pending<A> {
  readonly #scope: Scope;
  readonly #decode: Decode<A>;
  readonly #cancel: Cancel;

  constructor(handle: Handle, scope: Scope, decode: Decode<A>) {
    this.#scope = scope;
    this.#decode = decode;
    this.#cancel = new Cancel(handle, scope.scope);
  }

  /**
   * The one answer, or `null`. The first frame on the scope decides:
   *
   * 1. A response: the answer, decoded, whichever it is; the finish
   *    after it is read by nobody.
   * 2. The finish: no answer before it — the bare finish, `null`. A
   *    cancel ends a scope so, and so does a request the civilization could
   *    not serve.
   * 3. Any other frame: the `misrouted` error.
   * 4. Nothing, the connection gone: the `closed` error.
   */
  async wait(): Promise<A | null> {
    const scope = this.#scope;
    // One frame decides. The scope's requests are read by nobody, and
    // the finish that follows an answer is taken and let go of, with
    // no cancel: nothing is left to stop.
    scope.requestReceiver.letGo();
    const bytes = await scope.responseReceiver.next();
    scope.responseReceiver.disarm();
    if (bytes === undefined) {
      throw new OneShotError("closed");
    }
    let frame;
    try {
      frame = decodeServerFrame(bytes);
    } catch (cause) {
      throw new OneShotError("frame", cause);
    }
    switch (frame.kind) {
      case "response":
        try {
          return this.#decode(frame.payload);
        } catch (cause) {
          throw new OneShotError("response", cause);
        }
      case "response_finish":
        return null;
      default:
        throw new OneShotError("misrouted");
    }
  }

  /** End the scope where the cancel arrives, whether or not the answer was sent. */
  cancel(): Promise<void> {
    return this.#cancel.cancel();
  }
}

/** Send `request` and hand back its pending answer. */
export async function execute<Q, A>(handle: Handle, request: Q, encode: Encode<Q>, decode: Decode<A>): Promise<Pending<A>> {
  const scope = await open(handle, request, encode);
  return new Pending(handle, scope, decode);
}
