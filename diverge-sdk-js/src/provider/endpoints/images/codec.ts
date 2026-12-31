// The postcard forms of the shared types the Store's frames carry,
// and the reading every one of them shares.
//
// Not a barrel's: the frames of this family import it by path. The
// shared types are JSON where `shared` states them, and the Store's
// postcard writes them member by member in declaration order, as
// serde does: a `Reference` its registry and its name, a `Source` its
// variant's index and its content.
//
// Rust's `postcard::from_bytes` reads a value off the front of its
// bytes and leaves whatever follows unread, so `body` does too: a
// payload with bytes after its value is read, not refused.

import { Reader, type Writer } from "../postcard.js";
import { value, valueOf } from "../../../wire/decode.js";
import { json, tagged } from "../../../wire/encode.js";
import { Error } from "../../../shared/error.js";
import type { Reference } from "../../../shared/containers/request/reference.js";
import type { Source } from "../../../shared/containers/response/source.js";

/** A value read off the front of `bytes` by `read`, what follows it left unread. */
export function body<T>(bytes: Uint8Array, read: (reader: Reader) => T): T {
  return read(new Reader(value(bytes)));
}

/** A `Reference`: the registry, then the name, each a string. */
export function writeReference(writer: Writer, reference: Reference): void {
  writer.string(reference.registry).string(reference.name);
}

/** A `Reference`, read. */
export function readReference(reader: Reader): Reference {
  return { registry: reader.string(), name: reader.string() };
}

/** A sequence of strings: a count, then each. */
export function writeStrings(writer: Writer, strings: readonly string[]): void {
  writer.seq(strings, (w, s) => w.string(s));
}

/** A sequence of strings, read. */
export function readStrings(reader: Reader): string[] {
  return reader.seq((r) => r.string());
}

/** Index of `Source::Registry`. */
const REGISTRY = 0;
/** Index of `Source::Client`. */
const CLIENT = 1;
/** Index of `Source::Store`. */
const STORE = 2;

/** A `Source`: its variant's index, then the registry's reference for `registry`. */
export function writeSource(writer: Writer, source: Source): void {
  if (source === "client") {
    writer.varint(CLIENT);
  } else if (source === "store") {
    writer.varint(STORE);
  } else {
    writer.varint(REGISTRY).string(source.registry.reference);
  }
}

/** A `Source`, read; an index that is none of the three is the `option` postcard error's sibling, a thrown `RangeError`. */
export function readSource(reader: Reader): Source {
  const index = reader.varint();
  switch (index) {
    case REGISTRY:
      return { registry: { reference: reader.string() } };
    case CLIENT:
      return "client";
    case STORE:
      return "store";
    default:
      throw new RangeError(`no Source variant ${index}`);
  }
}

/** The tag, then the error's JSON: how every frame of the family carries `Error`. */
export function errorPayload(tag: number, error: Error): Uint8Array {
  return tagged(tag, json(Error, error));
}

/** The error after a tag, parsed. */
export function readError(rest: Uint8Array): Error {
  return Error.parse(valueOf(rest));
}
