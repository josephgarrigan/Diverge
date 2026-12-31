// Postcard as the provider protocol speaks it.
//
// Most of the provider's requests and many of its answers are
// postcard: no field names, every length and integer above a byte a
// varint, an enum its variant's INDEX, written in the order the type
// declares its members — which is the whole of the format's
// self-description. `wire/postcard.ts` holds the subset the filetree
// needs; this is the whole of what the provider's types use, beside
// it: raw bytes, single bytes, signed integers, fixed arrays and
// floats as well. It is not a barrel's: every frame that speaks
// postcard imports it by path, as a Rust frame calls `postcard`.
//
// The rules serde's postcard follows, and so this:
//
// 1. `u8` and `i8` are one byte as it is; every wider unsigned
//    integer, a length, a count and an enum's index is an unsigned
//    LEB128 varint; a wider signed integer is zigzagged first.
// 2. `bool` is one byte, `0` or `1`; `Option` a `0`, or a `1` and the
//    value.
// 3. A string, a `Vec<u8>` and any sequence lead with their length
//    as a varint; a fixed array, a tuple and a struct do not.
// 4. A unit variant is its index alone; a variant with content, the
//    index and the content.
// 5. `f32` and `f64` are their IEEE bytes, little-endian.
//
// Integers are JavaScript numbers: a varint above
// `Number.MAX_SAFE_INTEGER` is the `varint` error, since no size,
// time or count this wire carries is that large.

import { value } from "../../wire/decode.js";
import { PostcardError } from "../../wire/postcard.js";

export { PostcardError } from "../../wire/postcard.js";

const ENCODER = new TextEncoder();
const DECODER = new TextDecoder("utf-8", { fatal: true });

/** A reader over one payload, consuming it front to back. */
export class Reader {
  readonly #bytes: Uint8Array;
  #at = 0;

  constructor(bytes: Uint8Array) {
    this.#bytes = bytes;
  }

  /** `count` bytes as they are, with no length in front. */
  raw(count: number): Uint8Array {
    const end = this.#at + count;
    if (end > this.#bytes.length) {
      throw new PostcardError("truncated");
    }
    const slice = this.#bytes.slice(this.#at, end);
    this.#at = end;
    return slice;
  }

  /** One byte: a `u8`. */
  u8(): number {
    const byte = this.#bytes[this.#at];
    if (byte === undefined) {
      throw new PostcardError("truncated");
    }
    this.#at += 1;
    return byte;
  }

  /** One byte: an `i8`. */
  i8(): number {
    const byte = this.u8();
    return byte >= 128 ? byte - 256 : byte;
  }

  /** An unsigned varint: LEB128, up to ten bytes. */
  varint(): number {
    let value = 0;
    let scale = 1;
    for (let i = 0; i < 10; i += 1) {
      const byte = this.u8();
      value += (byte & 0x7f) * scale;
      if ((byte & 0x80) === 0) {
        if (!Number.isSafeInteger(value)) {
          throw new PostcardError("varint");
        }
        return value;
      }
      scale *= 128;
    }
    throw new PostcardError("varint");
  }

  /** A signed varint: zigzagged, then LEB128. */
  signed(): number {
    const zigzag = this.varint();
    return zigzag % 2 === 0 ? zigzag / 2 : -(zigzag + 1) / 2;
  }

  /** An `f64`: eight bytes, little-endian. */
  f64(): number {
    const bytes = this.raw(8);
    return new DataView(bytes.buffer, bytes.byteOffset, 8).getFloat64(0, true);
  }

  /** An `f32`: four bytes, little-endian. */
  f32(): number {
    const bytes = this.raw(4);
    return new DataView(bytes.buffer, bytes.byteOffset, 4).getFloat32(0, true);
  }

  /** One byte, `0` or `1`. */
  bool(): boolean {
    const byte = this.u8();
    if (byte > 1) {
      throw new PostcardError("bool");
    }
    return byte === 1;
  }

  /** A `0` for none, or a `1` and then the value `read`. */
  option<T>(read: (reader: Reader) => T): T | null {
    const byte = this.u8();
    if (byte === 0) {
      return null;
    }
    if (byte !== 1) {
      throw new PostcardError("option");
    }
    return read(this);
  }

  /** A varint length, then that many bytes as they are: a `Vec<u8>`. */
  bytes(): Uint8Array {
    return this.raw(this.varint());
  }

  /** A varint length, then that many bytes of UTF-8. */
  string(): string {
    const slice = this.bytes();
    try {
      return DECODER.decode(slice);
    } catch {
      throw new PostcardError("utf8");
    }
  }

  /** A varint count, then that many elements `read`. */
  seq<T>(read: (reader: Reader) => T): T[] {
    const count = this.varint();
    const items: T[] = [];
    for (let i = 0; i < count; i += 1) {
      items.push(read(this));
    }
    return items;
  }

  /** A varint count, then that many key and value pairs. */
  map<K, V>(key: (reader: Reader) => K, value: (reader: Reader) => V): Array<[K, V]> {
    return this.seq((reader) => [key(reader), value(reader)] as [K, V]);
  }

  /** Nothing left: a payload with bytes after its type is `trailing`. */
  end(): void {
    if (this.#at !== this.#bytes.length) {
      throw new PostcardError("trailing");
    }
  }
}

/** A writer building one payload, member by member. */
export class Writer {
  #parts: Uint8Array[] = [];
  #length = 0;

  /** Bytes as they are, with no length in front: a fixed array, or what another codec wrote. */
  raw(bytes: Uint8Array): this {
    this.#parts.push(bytes);
    this.#length += bytes.length;
    return this;
  }

  /** One byte: a `u8`. */
  u8(value: number): this {
    if (!Number.isInteger(value) || value < 0 || value > 255) {
      throw new RangeError(`not a u8: ${value}`);
    }
    return this.raw(Uint8Array.of(value));
  }

  /** One byte: an `i8`. */
  i8(value: number): this {
    if (!Number.isInteger(value) || value < -128 || value > 127) {
      throw new RangeError(`not an i8: ${value}`);
    }
    return this.raw(Uint8Array.of(value & 0xff));
  }

  /** An unsigned varint: LEB128. The value must be a safe integer. */
  varint(value: number): this {
    if (!Number.isSafeInteger(value) || value < 0) {
      throw new RangeError(`not an unsigned safe integer: ${value}`);
    }
    const out: number[] = [];
    let rest = value;
    while (rest >= 128) {
      out.push((rest % 128) | 0x80);
      rest = Math.floor(rest / 128);
    }
    out.push(rest);
    return this.raw(Uint8Array.from(out));
  }

  /** A signed varint: zigzagged, then LEB128. */
  signed(value: number): this {
    if (!Number.isSafeInteger(value)) {
      throw new RangeError(`not a safe integer: ${value}`);
    }
    return this.varint(value >= 0 ? value * 2 : -value * 2 - 1);
  }

  /** An `f64`: eight bytes, little-endian. */
  f64(value: number): this {
    const bytes = new Uint8Array(8);
    new DataView(bytes.buffer).setFloat64(0, value, true);
    return this.raw(bytes);
  }

  /** An `f32`: four bytes, little-endian. */
  f32(value: number): this {
    const bytes = new Uint8Array(4);
    new DataView(bytes.buffer).setFloat32(0, value, true);
    return this.raw(bytes);
  }

  /** One byte, `0` or `1`. */
  bool(value: boolean): this {
    return this.raw(Uint8Array.of(value ? 1 : 0));
  }

  /** A `0` for null, or a `1` and then the value, `write`-n. */
  option<T>(value: T | null | undefined, write: (writer: Writer, value: T) => void): this {
    if (value === null || value === undefined) {
      return this.raw(Uint8Array.of(0));
    }
    this.raw(Uint8Array.of(1));
    write(this, value);
    return this;
  }

  /** A varint length, then the bytes as they are: a `Vec<u8>`. */
  bytes(value: Uint8Array): this {
    this.varint(value.length);
    return this.raw(value);
  }

  /** A varint length, then the UTF-8. */
  string(value: string): this {
    return this.bytes(ENCODER.encode(value));
  }

  /** A varint count, then every element, `write`-n. */
  seq<T>(items: readonly T[], write: (writer: Writer, item: T) => void): this {
    this.varint(items.length);
    for (const item of items) {
      write(this, item);
    }
    return this;
  }

  /** A varint count, then every key and value pair. */
  map<K, V>(entries: ReadonlyArray<readonly [K, V]>, key: (writer: Writer, key: K) => void, value: (writer: Writer, value: V) => void): this {
    return this.seq(entries, (writer, [k, v]) => {
      key(writer, k);
      value(writer, v);
    });
  }

  /** The payload, as one array. */
  finish(): Uint8Array {
    const out = new Uint8Array(this.#length);
    let at = 0;
    for (const part of this.#parts) {
      out.set(part, at);
      at += part.length;
    }
    return out;
  }
}

/** `value` written by `write` into a fresh writer, as bytes. */
export function encode<T>(value: T, write: (writer: Writer, value: T) => void): Uint8Array {
  const writer = new Writer();
  write(writer, value);
  return writer.finish();
}

/** `bytes` read whole by `read`: bytes left over are the `trailing` error. */
export function decode<T>(bytes: Uint8Array, read: (reader: Reader) => T): T {
  const reader = new Reader(value(bytes));
  const decoded = read(reader);
  reader.end();
  return decoded;
}
