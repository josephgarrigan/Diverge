// How a type becomes a payload's bytes.
//
// A payload is never sent alone: it goes out behind a nine-byte
// header, and what an endpoint's `encode` hands back is the payload
// alone. Nearly every payload of the civilization's is one tag byte and
// then JSON, which is what these helpers write; the filetree's
// postcard has its own module.

import type { z } from "zod";
import { MAX_VALUE_SIZE } from "../limits.js";

/** An encoder: a value to the payload bytes that carry it. */
export type Encode<T> = (value: T) => Uint8Array;

const ENCODER = new TextEncoder();

/** Why a value could not be written. */
export type EncodeErrorKind = "body";

/**
 * A value its schema refuses: one the Rust type it is written for
 * could not hold — a member a `deny_unknown_fields` struct does not
 * have, a missing required member, a timestamp that is not one — so
 * there are no bytes of the Rust's to write for it. The cause is the
 * schema's own error.
 */
export class EncodeError extends Error {
  /** Which. */
  readonly kind: EncodeErrorKind;

  constructor(kind: EncodeErrorKind, cause?: unknown) {
    super("the value is not one its schema describes", cause === undefined ? undefined : { cause });
    this.name = "EncodeError";
    this.kind = kind;
  }
}

/** `text` as UTF-8. */
export function utf8(text: string): Uint8Array {
  return ENCODER.encode(text);
}

/**
 * `value` as `schema` states it: parsed by the schema, which builds
 * the value afresh in the schema's member order — the Rust's, since
 * the schema states the Rust type's JSON form — whatever order the
 * caller's object held its members in, drops what the Rust type
 * would not keep, and writes what the schema writes on parse (a
 * timestamp as chrono writes it, an MCP shape in rmcp's order). A
 * value the schema refuses is the `body` error.
 */
export function written<S extends z.ZodType>(schema: S, value: z.input<S>): z.output<S> {
  const parsed = schema.safeParse(value);
  if (!parsed.success) {
    throw new EncodeError("body", parsed.error);
  }
  return parsed.data;
}

/** Whether a list or a map holds nothing. */
function empty(value: object): boolean {
  return (Array.isArray(value) ? value.length : Object.keys(value).length) === 0;
}

/**
 * A `Vec` or a map the Rust skips when empty
 * (`skip_serializing_if = "Vec::is_empty"`, `"IndexMap::is_empty"`):
 * optional, since absent means empty, and an empty one dropped on
 * parse, so that what a caller writes as `[]` or `{}` goes out as
 * serde writes it — not at all.
 */
export function skipEmpty<S extends z.ZodType<object>>(schema: S) {
  return schema.optional().overwrite((value) => (value === undefined || empty(value) ? undefined : value));
}

/**
 * A member the Rust skips when `false` (`skip_serializing_if =
 * "std::ops::Not::not"`, `"is_false"`, `"FalseOr::is_false"`):
 * optional, since absent means `false`, and a `false` dropped on
 * parse, so that it goes out as serde writes it — not at all.
 */
export function skipFalse<S extends z.ZodType>(schema: S) {
  return schema.optional().overwrite((value) => (value === false ? undefined : value));
}

/**
 * `value` as compact JSON, in UTF-8, written as `schema` states it
 * (`written`): the Rust's member order, whatever the caller's.
 */
export function json<S extends z.ZodType>(schema: S, value: z.input<S>): Uint8Array {
  return ENCODER.encode(JSON.stringify(written(schema, value)));
}

/**
 * How many bytes `value` is as JSON: what is to be kept under
 * `MAX_VALUE_SIZE` is measured as it is written, which may be longer
 * than what it was read from.
 */
export function jsonSize<S extends z.ZodType>(schema: S, value: z.input<S>): number {
  return json(schema, value).length;
}

/** Whether `value` is, as JSON, no more than one value may be. */
export function jsonFits<S extends z.ZodType>(schema: S, value: z.input<S>): boolean {
  return jsonSize(schema, value) <= MAX_VALUE_SIZE;
}

/**
 * `value` as JSON text written as `serde_json` writes a
 * `serde_json::Value` holding it, members in the order they are given:
 * compact, or with `pretty` as `serde_json::to_string_pretty` writes it,
 * two spaces an indent and `": "` between a key and its value. It
 * differs from `JSON.stringify` only on numbers, which it writes as
 * the Rust does — the rules are `shared.canonical.bytes`'s: `2` for a
 * whole number, `-0.0`, `1e21` and not `1e+21`, `1e-6` and not
 * `0.000001`, `1000000000000000.0` and not `1000000000000000`. Where
 * bytes are hashed or compared against the Rust's, write them with
 * this; an ordinary frame is read by serde alike either way.
 */
export function serdeJson(value: unknown, pretty = false): string {
  return write(value, pretty ? "\n" : null);
}

/** `value` as `serdeJson` writes it, `newline` the line break and indent so far, `null` compact. */
function write(value: unknown, newline: string | null): string {
  if (value === null) {
    return "null";
  }
  switch (typeof value) {
    case "number":
      return number(value);
    case "bigint":
      return value.toString();
    case "string":
    case "boolean":
      return JSON.stringify(value);
    case "object": {
      const withJson = value as { toJSON?: () => unknown };
      if (typeof withJson.toJSON === "function") {
        return write(withJson.toJSON(), newline);
      }
      const inner = newline === null ? null : `${newline}  `;
      if (Array.isArray(value)) {
        const items = value.map((item) => (item === undefined || typeof item === "function" || typeof item === "symbol" ? "null" : write(item, inner)));
        return enclose("[", items, "]", newline);
      }
      const object = value as Record<string, unknown>;
      const members: string[] = [];
      for (const key of Object.keys(object)) {
        const member = object[key];
        if (member === undefined || typeof member === "function" || typeof member === "symbol") {
          continue;
        }
        members.push(`${JSON.stringify(key)}${newline === null ? ":" : ": "}${write(member, inner)}`);
      }
      return enclose("{", members, "}", newline);
    }
    default:
      return "null";
  }
}

/** Items between `open` and `close`: compact, or one to a line, indented a step past `newline`; `{}` and `[]` when none. */
function enclose(open: string, items: string[], close: string, newline: string | null): string {
  if (newline === null || items.length === 0) {
    return `${open}${items.join(",")}${close}`;
  }
  return `${open}${newline}  ${items.join(`,${newline}  `)}${newline}${close}`;
}

/** The largest magnitude a 64-bit integer the Rust reads a number into reaches. */
const U64_END = 2 ** 64;
const I64_START = -(2 ** 63);

/** A number as `serde_json` writes it: rules 1 to 4 of `shared.canonical.bytes`. */
function number(value: number): string {
  if (!Number.isFinite(value)) {
    return "null";
  }
  if (Object.is(value, -0)) {
    return "-0.0";
  }
  if (Number.isInteger(value) && value >= I64_START && value < U64_END) {
    return BigInt(value).toString();
  }
  return ryu(value);
}

/**
 * A finite, non-zero `f64` as `ryu::Buffer::format_finite` writes it.
 * JavaScript's own shortest round-trip digits are ryu's digits; only
 * where the point goes and how the exponent is spelled differ.
 */
function ryu(value: number): string {
  const sign = value < 0 ? "-" : "";
  // The shortest digits and the exponent of the first, from
  // JavaScript's exponent form: `d.ddde±x`.
  const [mantissa, exponent] = Math.abs(value).toExponential().split("e") as [string, string];
  const digits = mantissa.replace(".", "");
  const length = digits.length;
  // 10^(kk-1) <= value < 10^kk, ryu's `kk`; `k` the exponent of the last digit.
  const kk = Number(exponent) + 1;
  const k = kk - length;
  if (k >= 0 && kk <= 16) {
    return `${sign}${digits}${"0".repeat(k)}.0`;
  }
  if (kk > 0 && kk <= 16) {
    return `${sign}${digits.slice(0, kk)}.${digits.slice(kk)}`;
  }
  if (kk > -5 && kk <= 0) {
    return `${sign}0.${"0".repeat(-kk)}${digits}`;
  }
  const rest = length === 1 ? "" : `.${digits.slice(1)}`;
  return `${sign}${digits[0]}${rest}e${kk - 1}`;
}

/**
 * One tag byte, then `body` — or the tag alone for a variant that
 * carries nothing. The shape of every tagged payload on the wire.
 */
export function tagged(tag: number, body?: Uint8Array): Uint8Array {
  if (body === undefined) {
    return Uint8Array.of(tag);
  }
  const out = new Uint8Array(1 + body.length);
  out[0] = tag;
  out.set(body, 1);
  return out;
}

/**
 * Where a payload writes itself: a buffer that can only be APPENDED
 * to. A frame's header is written first and its payload appended
 * behind it, and nothing on this surface can reach a byte that was
 * already there — no indexing, no clearing, no truncating. It grows as
 * it is written, since a payload's encoded length is not known until
 * it is encoded.
 */
export class Writer {
  #buffer: Uint8Array<ArrayBuffer>;
  #length = 0;

  /** An empty writer, with room for `capacity` bytes before it grows. */
  constructor(capacity = 64) {
    this.#buffer = new Uint8Array(Math.max(1, capacity));
  }

  /** Append bytes. */
  extendFromSlice(bytes: Uint8Array): void {
    this.reserve(bytes.length);
    this.#buffer.set(bytes, this.#length);
    this.#length += bytes.length;
  }

  /** Reserve capacity for `additional` more bytes: capacity only, and `len` does not change. */
  reserve(additional: number): void {
    const needed = this.#length + additional;
    if (needed <= this.#buffer.length) {
      return;
    }
    const grown = new Uint8Array(Math.max(needed, 2 * this.#buffer.length));
    grown.set(this.#buffer.subarray(0, this.#length));
    this.#buffer = grown;
  }

  /** How many bytes this writer has appended. */
  len(): number {
    return this.#length;
  }

  /** Whether nothing has been appended yet. */
  isEmpty(): boolean {
    return this.#length === 0;
  }

  /** What was written, copied out. */
  bytes(): Uint8Array {
    return this.#buffer.slice(0, this.#length);
  }
}
