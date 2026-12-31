// What a server's response frame carries for an agent container run.

import { z } from "zod";
import { DecodeError, over, splitTag, valueOf } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Id } from "../../../../../../../shared/containers/response/id.js";
import { Error } from "../../../../../../../shared/error.js";
import { AgenticLoopChunk } from "./chunk.js";

/**
 * A run's answer: the container's id, then the agent's conversation
 * for as long as the scope lives, each loop of it bracketed by the
 * proxy's own word that it began and that it ended — or a
 * refusal, or a failure.
 *
 * A payload leads with one byte saying which — `0` `id`, `6`
 * `error`, `7` `chunk`, `8` `active`, `9` `inactive`, `10`
 * `unsupported`, `11` `proof_failed`; `1` through `5` are unused —
 * and the rest is that variant's own JSON, or
 * nothing: the four bare words carry nothing after the byte.
 *
 * | the scope | means |
 * |-----------|-------|
 * | an id, then quiet, and stays open | the container is running, and no loop has run |
 * | an id, an active, then chunks, and stays open | the container is running, a loop is running, and the agent is speaking |
 * | …an active, chunks, an inactive, and stays open | that loop ran and ended; the agent is quiet until the next message |
 * | unsupported, then a finish | it never started: the provider runs no containers |
 * | proof failed, then a finish | it never started: the caller supplied the image and did not prove it holds it |
 * | an error, then a finish | it never came up, or it is gone |
 * | a finish, with no error | the run is over — a cancel, or the container's own end |
 *
 * The conversation is this stream: an `enqueue` with no loop running
 * starts one, an enqueue while one runs joins the queue, and either
 * way what the agent says arrives here, chunk by chunk, in order. The
 * proxy marks the loop, and only the proxy can: `active` before a
 * loop's first chunk, `inactive` after its last, so a caller knows
 * whether the agent is busy from the stream alone.
 *
 * The tag is not decoration: a chunk is told apart by a `type`
 * inside it, while an `error` is an arbitrary JSON value — possibly an
 * object with a `type` member. The byte in front keeps a provider's
 * error from being read as a chunk, and keeps `active` and
 * `inactive` the proxy's alone.
 */
export const Frame = z.union([
  /** The container's id. Tag `0`. Arrives once, whenever the provider has it. */
  z.strictObject({ id: Id }),
  /** A failure: the container never came up, or is gone. Tag `6`. The last response of its scope. */
  z.strictObject({ error: Error }),
  /** One chunk of the agent's conversation, within a loop. Tag `7`. */
  z.strictObject({ chunk: AgenticLoopChunk }),
  /** A loop began: the agent's server took the message and is working. Tag `8`, and nothing after it. */
  z.literal("active"),
  /** A loop ended, however it ended. Tag `9`, and nothing after it. */
  z.literal("inactive"),
  /** Refused: the provider runs no containers — its `containers` capability is `false`. Tag `10`. */
  z.literal("unsupported"),
  /** Refused: the provider took the image from the caller, and the caller did not prove it holds it. Tag `11`. */
  z.literal("proof_failed"),
  /**
   * In the place of the `id`, the error there was to answer with is over
   * `MAX_VALUE_SIZE`, and the run failed: the finish follows. After the
   * `id`, one chunk is, and is not sent: the conversation goes on. Tag `12`.
   *
   * One sent over the limit all the same is read as this.
   */
  z.literal("too_large"),
]);
export type Frame = z.infer<typeof Frame>;

const ID = 0;
const ERROR = 6;
/** Tag of `chunk`: a provider relaying the proxy's begin stream writes it in front of each chunk's JSON. */
export const CHUNK = 7;
/** Tag of `active`. */
export const ACTIVE = 8;
/** Tag of `inactive`. */
export const INACTIVE = 9;
const UNSUPPORTED = 10;
const PROOF_FAILED = 11;
const TOO_LARGE = 12;

/** The tag, then the variant's JSON, or the tag alone for the four bare words. */
export function encode(frame: Frame): Uint8Array {
  if (frame === "too_large") {
    return tagged(TOO_LARGE);
  }
  switch (frame) {
    case "active":
      return tagged(ACTIVE);
    case "inactive":
      return tagged(INACTIVE);
    case "unsupported":
      return tagged(UNSUPPORTED);
    case "proof_failed":
      return tagged(PROOF_FAILED);
  }
  if ("id" in frame) return tagged(ID, json(Id, frame.id));
  if ("error" in frame) return tagged(ERROR, json(Error, frame.error));
  return tagged(CHUNK, json(AgenticLoopChunk, frame.chunk));
}

/** The frame out of its payload, each variant's JSON parsed by its schema; a tag that names no variant is the `unexpected_tag` error. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  if (over(rest)) {
    return "too_large";
  }
  switch (tag) {
    case ID:
      return { id: Id.parse(valueOf(rest)) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    case CHUNK:
      return { chunk: AgenticLoopChunk.parse(valueOf(rest)) };
    case ACTIVE:
      return "active";
    case INACTIVE:
      return "inactive";
    case UNSUPPORTED:
      return "unsupported";
    case PROOF_FAILED:
      return "proof_failed";
    case TOO_LARGE:
      return "too_large";
    default:
      throw new DecodeError("unexpected_tag", tag);
  }
}
