// A terminal held by the provider: opened, attached, written to,
// resized and closed by its id, on the run scope's channels.
//
// The rules:
//
// 1. `open` starts a terminal and answers its id, which names it on
//    every channel after; it lives until `close`, until its shell
//    exits, or until the run ends — nothing else ends it.
// 2. `attach` streams its output: what it said while nobody was
//    attached (its scrollback, the last `SCROLLBACK` bytes) first,
//    then what it says, then how its shell ended. Dropping the attach
//    only detaches; a second attach takes the place of the first.
// 3. `stdin` writes bytes to it and `resize` sets its size, each
//    answered by one `Answer` once done. A caller sends its next
//    `stdin` once the last is answered, which keeps them in order.
// 4. An id that names no open terminal is answered with an error.

import { z } from "zod";
import { content, DecodeError, splitTag, valueOf } from "../../../wire/decode.js";
import { json, tagged } from "../../../wire/encode.js";
import { Error } from "../../error.js";

/** How many bytes of output a terminal keeps while nobody is attached: the oldest go first. */
export const SCROLLBACK = 1024 * 1024;

const u32 = z.number().int().min(0).max(0xffffffff);
const u16 = z.number().int().min(0).max(0xffff);

/** A terminal, by its id. */
export const Id = z.object({
  /** The id `open` answered. */
  id: u32,
});
export type Id = z.infer<typeof Id>;

/** A terminal's new size, by its id. */
export const Resize = z.object({
  /** The id `open` answered. */
  id: u32,
  /** Characters across a line. */
  cols: u16,
  /** Lines down the screen. */
  rows: u16,
});
export type Resize = z.infer<typeof Resize>;

/** Bytes for a terminal's stdin: its id as a `u32` big-endian, then the bytes as they are. */
export const Stdin = z.object({
  /** The id `open` answered. */
  id: u32,
  /** What is written, verbatim. */
  bytes: z.custom<Uint8Array>((value) => value instanceof Uint8Array),
});
export type Stdin = z.infer<typeof Stdin>;

/** A stdin with no id in front: fewer than four bytes. */
export class Short extends globalThis.Error {
  constructor() {
    super("terminal stdin holds no id");
    this.name = "Short";
  }
}

const be32 = (value: number): Uint8Array => {
  const out = new Uint8Array(4);
  new DataView(out.buffer).setUint32(0, value, false);
  return out;
};

const read32 = (bytes: Uint8Array): number => new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(0, false);

/** A stdin's payload: the id, then the bytes. */
export function encodeStdin(stdin: Stdin): Uint8Array {
  const out = new Uint8Array(4 + stdin.bytes.length);
  out.set(be32(stdin.id), 0);
  out.set(stdin.bytes, 4);
  return out;
}

/** A stdin out of its payload; fewer than four bytes is `Short`. */
export function decodeStdin(bytes: Uint8Array): Stdin {
  if (bytes.length < 4) {
    throw new Short();
  }
  return { id: read32(bytes), bytes: content(bytes.subarray(4)) };
}

/** Tag for `opened`. */
export const OPENED = 0;
/** Tag for `done`. */
export const DONE = 0;
/** Tag for `error`, of either answer. */
export const ERROR = 1;

/** What `open` is answered with: tag `0` and the id as a `u32` big-endian, or tag `1` and the error's JSON. */
export const Opened = z.union([
  /** The terminal runs, by this id. */
  z.strictObject({ opened: u32 }),
  /** No terminal started, and why. */
  z.strictObject({ error: Error }),
]);
export type Opened = z.infer<typeof Opened>;

/** What `stdin`, `resize` and `close` are answered with: tag `0`, done, or tag `1` and the error's JSON. */
export const Answer = z.union([
  /** Done. */
  z.literal("done"),
  /** Not done, and why — an id that names no open terminal among the reasons. */
  z.strictObject({ error: Error }),
]);
export type Answer = z.infer<typeof Answer>;

/** An `Opened`'s payload. */
export function encodeOpened(opened: Opened): Uint8Array {
  return "opened" in opened ? tagged(OPENED, be32(opened.opened)) : tagged(ERROR, json(Error, opened.error));
}

/** An `Opened` out of its payload; no id after the tag is `empty`. */
export function decodeOpened(bytes: Uint8Array): Opened {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case OPENED:
      if (rest.length < 4) {
        throw new AnswerError("empty");
      }
      return { opened: read32(rest) };
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new AnswerError("unexpected_tag", tag);
  }
}

/** An `Answer`'s payload. */
export function encodeAnswer(answer: Answer): Uint8Array {
  return answer === "done" ? tagged(DONE) : tagged(ERROR, json(Error, answer.error));
}

/** An `Answer` out of its payload. */
export function decodeAnswer(bytes: Uint8Array): Answer {
  const [tag, rest] = splitTag(bytes);
  switch (tag) {
    case DONE:
      return "done";
    case ERROR:
      return { error: Error.parse(valueOf(rest)) };
    default:
      throw new AnswerError("unexpected_tag", tag);
  }
}

/**
 * An answer that did not decode: no tag, or no id after it; a tag no
 * variant is; or an error whose JSON did not parse. The shared
 * `DecodeError`, whose `empty` covers a missing id too.
 */
export class AnswerError extends DecodeError {}
