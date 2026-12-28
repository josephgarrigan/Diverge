// Performing a push: opening the scope, answering the provider's
// asks for the image, and the push as it is told.

import { CHUNK_SIZE } from "../../../../../index.js";
import type { Handle } from "../../../../../wire/client/handle.js";
import type { Receiver } from "../../../../../wire/client/receiver.js";
import { decodeServerFrame } from "../../../../../wire/frame/server.js";
import type { Image } from "../../../../../shared/containers/request/image.js";
import * as manifest_response from "../../../../../shared/containers/oci/manifest/response/frame.js";
import type { OciStore } from "../../../../client/oci_store.js";
import * as base from "../../../execute.js";
import * as request from "./request/index.js";
import * as channel_request from "../server/channel_request/index.js";
import * as response from "../server/response/index.js";

/** What ends the push short of the image: the six refusals, and the provider's error. */
type Kinds = "insufficient_capacity" | "unavailable" | "proof_failed" | "malformed" | "unsupported" | "platform_not_found" | "refused";

/**
 * The push, one frame per item, in the order the provider sends them:
 * zero or more `blob` answers, then `pushed` or `exists`, then the
 * end. A refusal and the provider's error are the last thing, as an
 * `ExecuteStreamError` of its kind — the error's value its `refusal`
 * — with nothing after it.
 */
export type ExecuteStream = base.ExecuteStream<response.Frame, Kinds>;

/** Why the stream stopped short of the image pushed. */
export const ExecuteStreamError = base.ExecuteStreamError;
export type ExecuteStreamError = base.ExecuteStreamError<Kinds>;

/** The answers that end the push as an error. */
function terminal(frame: response.Frame) {
  if (typeof frame === "string") {
    return { kind: frame } as const;
  }
  if ("error" in frame) {
    return { kind: "refused", refusal: frame.error } as const;
  }
  return undefined;
}

/**
 * Ask the provider to push the image, answer what it asks of the
 * image from `store`, and read what the push says.
 *
 * A provider that takes the image from the caller asks for its
 * manifest, its blobs and the proof before it answers anything but
 * progress, so `serve` starts right after the request goes out,
 * answering every channel the provider opens on the scope from
 * `store`, each ask on its own, exactly as a run answers the same
 * asks. Reads nothing before returning. A caller opens one channel
 * on a push, its cancel: the stream let go of before its finish sends
 * it by itself, and the provider stops the push where it arrives.
 */
export async function execute(handle: Handle, frame: request.Frame, store: OciStore): Promise<ExecuteStream> {
  const scope = await base.open(handle, request.encode(frame));
  void serve(scope.requestReceiver, handle, scope.scope, frame.image, store);
  return new base.ExecuteStream<response.Frame, Kinds>(scope, response.decode, terminal, true);
}

/**
 * Read every channel request the provider opens on `scope` and answer
 * it from `store`, until the scope's request stream ends. `image` is
 * the push's own, which every ask is about. A frame that is not a
 * channel request is passed over; an ask that will not decode is a
 * channel this end cannot serve, answered as such: the finish with
 * nothing before it.
 *
 * What `execute` runs for the scope it opens, public for a caller
 * that opened the push's scope itself and wants its asks answered
 * from a store all the same: a civilization.
 */
export async function serve(requests: Receiver<Uint8Array>, handle: Handle, scope: number, image: Image, store: OciStore): Promise<void> {
  for await (const bytes of requests) {
    let envelope;
    try {
      envelope = decodeServerFrame(bytes);
    } catch {
      continue;
    }
    if (envelope.kind !== "channel_request") {
      continue;
    }
    let ask: channel_request.Frame;
    try {
      ask = channel_request.decode(envelope.payload);
    } catch {
      void finish(handle, scope, envelope.channel);
      continue;
    }
    void answer(handle, scope, envelope.channel, ask, image, store);
  }
}

/**
 * One ask answered from `store`: the manifest whole, the blob in
 * pieces of at most `CHUNK_SIZE`, the proof's 32 bytes — each only
 * where the store holds it — then the finish. A frame the connection
 * will not take stops the answer, and the finish is tried once more.
 */
async function answer(handle: Handle, scope: number, channel: number, ask: channel_request.Frame, image: Image, store: OciStore): Promise<void> {
  try {
    if ("oci_manifest" in ask) {
      const manifest = await store.manifest(image, ask.oci_manifest.digest);
      if (manifest !== undefined) {
        await handle.sendChannelResponse(scope, channel, manifest_response.encode({ media_type: manifest.media_type, body: manifest.body }));
      }
    } else if ("oci_blob" in ask) {
      const pieces = await store.blob(image, ask.oci_blob.digest);
      if (pieces !== undefined) {
        for await (const piece of pieces) {
          for (let at = 0; at < piece.length; at += CHUNK_SIZE) {
            await handle.sendChannelResponse(scope, channel, piece.subarray(at, Math.min(at + CHUNK_SIZE, piece.length)));
          }
        }
      }
    } else {
      const proof = await store.prove(image, ask.oci_prove);
      if (proof !== undefined) {
        await handle.sendChannelResponse(scope, channel, proof);
      }
    }
  } catch {
    // Stopped: the finish below is all that is left to send.
  }
  await finish(handle, scope, channel);
}

/** The channel's finish; a connection that will not take it has nobody to tell. */
async function finish(handle: Handle, scope: number, channel: number): Promise<void> {
  try {
    await handle.sendChannelResponseFinish(scope, channel);
  } catch {
    return;
  }
}
