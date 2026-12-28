// A generation: a number, written in decimal.

import { z } from "zod";

/**
 * A generation: a number with no greatest value, written in decimal.
 * The rules:
 *
 * 1. Digits, and nothing else. One or more of the ASCII digits `0`
 *    through `9`: no sign, no space, no separator. However many:
 *    there is no longest.
 * 2. Its value is the number the digits write. Zeros in front add
 *    nothing: `007` is `7`, and is kept as `7`.
 * 3. Compared by value, whatever their lengths: `10` is greater than
 *    `9`. `compare` says which of two is the greater; as strings they
 *    do not sort by value, and as numbers they do not fit.
 * 4. A string, on the wire. A JSON number is read by most as a float
 *    or a fixed width, and a generation fits in neither.
 *
 * A string that breaks rule 1 is no generation: it does not parse,
 * and a request that carries it is malformed.
 */
export const Generation = z
  .string()
  .refine((digits) => why(digits) === null, { message: "a generation is one or more ASCII digits and nothing else" })
  .overwrite(kept);
export type Generation = z.infer<typeof Generation>;

/** Which rule a string broke. */
export type GenerationErrorKind = "empty" | "not_digits";

/**
 * The rule a string broke: no characters; or a character that is not
 * an ASCII digit.
 */
export class GenerationError extends Error {
  /** Which. */
  readonly kind: GenerationErrorKind;

  constructor(kind: GenerationErrorKind) {
    super(kind === "empty" ? "a generation is at least one digit" : "a generation is ASCII digits and nothing else");
    this.name = "GenerationError";
    this.kind = kind;
  }
}

/** Which rule `digits` breaks, read in the Rust's order, or `null`. */
function why(digits: string): GenerationErrorKind | null {
  if (digits.length === 0) {
    return "empty";
  }
  return /^[0-9]+$/.test(digits) ? null : "not_digits";
}

/** Rule 2: the digits without the zeros in front. */
function kept(digits: string): string {
  const value = digits.replace(/^0+/, "");
  return value.length === 0 ? "0" : value;
}

/**
 * `digits` as a generation, kept without the zeros in front, or the
 * `GenerationError` saying which rule it breaks. The Rust's
 * `Generation::new`.
 */
export function parse(digits: string): Generation {
  const kind = why(digits);
  if (kind !== null) {
    throw new GenerationError(kind);
  }
  return kept(digits);
}

/**
 * The generation one greater than this. Worked on the digits, so no
 * generation is too long for it. Throws the `GenerationError` for a
 * string that is no generation.
 */
export function next(generation: Generation): Generation {
  const digits = parse(generation);
  // The nines at the end turn to zeros, and the digit before them is
  // one more.
  let nines = 0;
  while (nines < digits.length && digits[digits.length - 1 - nines] === "9") {
    nines += 1;
  }
  const zeros = "0".repeat(nines);
  if (nines === digits.length) {
    // Every digit was a nine.
    return `1${zeros}`;
  }
  const at = digits.length - 1 - nines;
  return `${digits.slice(0, at)}${String.fromCharCode(digits.charCodeAt(at) + 1)}${zeros}`;
}

/**
 * Rule 3: how `a` stands to `b` by value — negative where it is the
 * lesser, zero where they are the same number, positive where it is
 * the greater. With no zeros in front, the longer is the greater, and
 * of two as long the one that sorts later: nothing is read into a
 * number, so no generation is too long to compare. Throws the
 * `GenerationError` for a string that is no generation.
 */
export function compare(a: Generation, b: Generation): number {
  const left = parse(a);
  const right = parse(b);
  if (left.length !== right.length) {
    return left.length < right.length ? -1 : 1;
  }
  return left < right ? -1 : left > right ? 1 : 0;
}

/**
 * A count is a generation: what a clock reads, for one. A `bigint`,
 * as the Rust's is a `u128`: a count past 2^53 is not a `number`'s to
 * hold. One below zero is no count, and is the `GenerationError`.
 */
export function fromBigInt(value: bigint): Generation {
  return parse(value.toString());
}
