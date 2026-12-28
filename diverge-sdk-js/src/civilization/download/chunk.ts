// One piece of one file, and which file.

import { z } from "zod";
import { jsonOf } from "../../wire/decode.js";

/**
 * A chunk as JSON writes it: the path, and how many bytes, never
 * the bytes — what a client that prints what the civilization answered
 * sees. The bytes themselves are the wire's, read by `decode`.
 */
export const ChunkJson = z.object({
  /** The file's path, as components. */
  path: z.array(z.string()),
  /** How many bytes the piece carried. */
  bytes: z.number().int().nonnegative(),
});
export type ChunkJson = z.infer<typeof ChunkJson>;

/**
 * One piece of one file in a download, with the file's path. The
 * chunks of a file carry the empty path: the file is what was asked
 * for. The chunks of a file in a directory carry its path within
 * that directory, as components. Every chunk carries its path, the
 * file's chunks are consecutive and in order, and files come in
 * bytewise order of their paths. A zero-byte file is exactly one
 * chunk with an empty body.
 */
export interface Chunk {
  /** The file, relative to what was asked for: empty for the file itself. */
  readonly path: string[];
  /** The piece: at most `CHUNK_SIZE` bytes, appended to the pieces before it. */
  readonly body: Uint8Array;
}

/** Which way a chunk could not be read. */
export type ChunkErrorKind = "short" | "path";

/**
 * A chunk that could not be read: fewer bytes than the length prefix,
 * or than the path it counts (`short`); or a path that did not parse
 * as a JSON array of strings (`path`), the parse's failure the cause.
 */
export class ChunkError extends globalThis.Error {
  /** Which. */
  readonly kind: ChunkErrorKind;

  constructor(kind: ChunkErrorKind, cause?: unknown) {
    super(kind === "short" ? "download chunk is shorter than its path" : "download chunk path did not parse", cause === undefined ? undefined : { cause });
    this.name = "ChunkError";
    this.kind = kind;
  }
}

/**
 * A chunk out of its wire bytes: a `u32`, big-endian, then that many
 * bytes of JSON — the path as an array of strings — then the body,
 * raw to the end of the payload. Fewer bytes than the length counts,
 * or a path that is not an array of strings, is the `ChunkError`.
 */
export function decode(bytes: Uint8Array): Chunk {
  if (bytes.length < 4) {
    throw new ChunkError("short");
  }
  const length = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, false);
  if (bytes.length < 4 + length) {
    throw new ChunkError("short");
  }
  let parsed;
  try {
    parsed = z.array(z.string()).safeParse(jsonOf(bytes.subarray(4, 4 + length)));
  } catch (cause) {
    throw new ChunkError("path", cause);
  }
  if (!parsed.success) {
    throw new ChunkError("path", parsed.error);
  }
  return { path: parsed.data, body: bytes.subarray(4 + length) };
}
