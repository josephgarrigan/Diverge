// What a server's response frame carries for a tool container run.

import { z } from "zod";
import { DecodeError, jsonOf, splitTag } from "../../../../../../../wire/decode.js";
import { json, tagged } from "../../../../../../../wire/encode.js";
import { Id } from "./id.js";
import { Error } from "../../../../../../../shared/error.js";

/**
 * A run's answer: the container's id, then the proxy's word whenever
 * the container goes active and inactive, for as long as the scope
 * lives — or a refusal, or a failure. A payload leads with one byte
 * saying which — `0` `id`, `6` `error`, `7` `active`, `8` `inactive`,
 * `9` `unsupported`, `10` `proof_failed`; `1` through `5` are unused
 * — and the rest is that variant's own JSON, or
 * nothing: the four bare words carry nothing after the byte.
 *
 * | the scope | means |
 * |-----------|-------|
 * | an id, then quiet, and stays open | the container is running, and no exchange has been in flight |
 * | an id, an active, and stays open | the container is running and serving: one or more MCP exchanges are in flight |
 * | …an active, an inactive, and stays open | the last in flight has been answered; the container is idle until the next |
 * | unsupported or proof failed, then a finish | it never started; nothing was fetched and nothing was deployed |
 * | an error, then a finish | it never came up, or it is gone |
 * | a finish, with no error | the run is over — a cancel, or the container's own end |
 *
 * An exchange is one of the four MCP calls a caller opens into the
 * container; notifications are no exchange. The proxy counts them in
 * flight and the provider relays `active` when the count goes from
 * none to one and `inactive` when it goes from one to none. The id
 * says that the container's program answered its registration and
 * that its MCP server answered the proxy's one `server/discover` or,
 * failing that, its one `initialize`, since the name is read from
 * that answer, and it says no more: a provider knows when a
 * CONTAINER has started, and not what the thing inside it does after.
 * The channels find out, one exchange at a time.
 */
export const Frame = z.union([
  /** The container's id, and its MCP server's name. Tag `0`. Arrives once, whenever the provider has it: after the container's program registered, since the name is read then. See `Id`. */
  z.strictObject({ id: Id }),
  /** A failure: the container is not running and will not be. Tag `6`; the one variant that ends the scope rather than adding to it. */
  z.strictObject({ error: Error }),
  /** An exchange is in flight where none was. Tag `7`, and nothing after it. */
  z.literal("active"),
  /** The last exchange in flight has been answered. Tag `8`, and nothing after it. */
  z.literal("inactive"),
  /** Refused: the provider runs no containers. Tag `9`, and nothing after it. */
  z.literal("unsupported"),
  /** Refused: the provider took the image from the caller, and the caller did not prove it holds it. Tag `10`, and nothing after it. */
  z.literal("proof_failed"),
]);
export type Frame = z.infer<typeof Frame>;

const ID = 0;
const ERROR = 6;
/** Tag for `active`. Public, so a relay writes the one byte that is the whole frame. */
export const ACTIVE = 7;
/** Tag for `inactive`. Public, so a relay writes the one byte that is the whole frame. */
export const INACTIVE = 8;
const UNSUPPORTED = 9;
const PROOF_FAILED = 10;

/** The tag, then the variant's JSON; the bare words are the tag alone. */
export function encode(frame: Frame): Uint8Array {
  switch (frame) {
    case "active":
      return Uint8Array.of(ACTIVE);
    case "inactive":
      return Uint8Array.of(INACTIVE);
    case "unsupported":
      return Uint8Array.of(UNSUPPORTED);
    case "proof_failed":
      return Uint8Array.of(PROOF_FAILED);
  }
  if ("id" in frame) return tagged(ID, json(Id, frame.id));
  return tagged(ERROR, json(Error, frame.error));
}

/** The frame out of its payload, each variant parsed by its schema: an empty one, a tag that is none of these, or a body that does not parse is the `DecodeError`. */
export function decode(bytes: Uint8Array): Frame {
  const [tag, rest] = splitTag(bytes);
  try {
    switch (tag) {
      case ID:
        return { id: Id.parse(jsonOf(rest)) };
      case ERROR:
        return { error: Error.parse(jsonOf(rest)) };
      case ACTIVE:
        return "active";
      case INACTIVE:
        return "inactive";
      case UNSUPPORTED:
        return "unsupported";
      case PROOF_FAILED:
        return "proof_failed";
    }
  } catch (cause) {
    throw new DecodeError("body", undefined, cause);
  }
  throw new DecodeError("unexpected_tag", tag);
}
