// A scope-opening request as most of this wire writes one: its tag,
// then the request as JSON.
//
// Internal: the codec every request frame here shares. Each request
// states its own tag beside its frame, as the Rust does, and the table
// in `client_request.ts` is the only place they meet.

import type { z } from "zod";
import { DecodeError, valueOf, splitTag } from "../../../wire/decode.js";
import { json, tagged } from "../../../wire/encode.js";

/** The tag, then `value` as JSON, written as `schema` states it (`wire.encode.json`): the Rust's member order, whatever the caller's. */
export function encode<S extends z.ZodType>(tag: number, schema: S, value: z.input<S>): Uint8Array {
  return tagged(tag, json(schema, value));
}

/**
 * The request out of its payload: the tag checked — a payload with
 * none is `empty`, another request's is `unexpected_tag` — and the
 * rest parsed by `schema`, which failing is `body`.
 */
export function decode<S extends z.ZodType>(tag: number, schema: S, bytes: Uint8Array): z.output<S> {
  const [found, rest] = splitTag(bytes);
  if (found !== tag) {
    throw new DecodeError("unexpected_tag", found);
  }
  const parsed = schema.safeParse(valueOf(rest));
  if (!parsed.success) {
    throw new DecodeError("body", undefined, parsed.error);
  }
  return parsed.data;
}
