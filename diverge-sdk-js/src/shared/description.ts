// One short line of plain text: an image's description.

import { z } from "zod";

/** The most characters a description holds, counted as Unicode scalar values. */
export const DESCRIPTION_CHARACTERS = 132;

/**
 * One short line of plain text: what an image's description is made
 * of. The rules:
 *
 * 1. Plain text. One line: no control character — no newline, no
 *    tab — anywhere in it.
 * 2. Short. At least one character, and at most
 *    `DESCRIPTION_CHARACTERS`, counted as Unicode scalar values.
 * 3. Trimmed. No whitespace at its start or its end, so that two
 *    descriptions that read the same are the same.
 *
 * A string that breaks a rule is no description: it does not parse.
 */
export const Description = z
  .string()
  .refine((text) => !/\p{Cc}/u.test(text), { message: "a description is one line: it holds no control character" })
  .refine(
    (text) => {
      const characters = [...text].length;
      return characters >= 1 && characters <= DESCRIPTION_CHARACTERS;
    },
    { message: `a description is 1 to ${DESCRIPTION_CHARACTERS} characters` },
  )
  .refine((text) => text === text.trim(), { message: "a description has no whitespace at its start or its end" });
export type Description = z.infer<typeof Description>;

/** Which rule a string broke. */
export type DescriptionErrorKind = "empty" | "long" | "control" | "untrimmed";

/**
 * The rule a string broke: no characters; more than
 * `DESCRIPTION_CHARACTERS`, with how many; a control character; or
 * whitespace at the start or the end.
 */
export class DescriptionError extends Error {
  /** Which. */
  readonly kind: DescriptionErrorKind;
  /** How many characters, for `long`. */
  readonly characters: number | undefined;

  constructor(kind: DescriptionErrorKind, characters?: number) {
    super(
      kind === "empty"
        ? "a description is empty"
        : kind === "long"
          ? `a description is ${characters} characters, more than ${DESCRIPTION_CHARACTERS}`
          : kind === "control"
            ? "a description holds a control character"
            : "a description starts or ends with whitespace",
    );
    this.name = "DescriptionError";
    this.kind = kind;
    this.characters = characters;
  }
}

/** Which rule `text` breaks, as a `DescriptionError`, or `undefined` when it is a description. Checked in the Rust's order. */
export function check(text: string): DescriptionError | undefined {
  const characters = [...text].length;
  if (characters === 0) {
    return new DescriptionError("empty");
  }
  if (characters > DESCRIPTION_CHARACTERS) {
    return new DescriptionError("long", characters);
  }
  if (/\p{Cc}/u.test(text)) {
    return new DescriptionError("control");
  }
  if (text.trim() !== text) {
    return new DescriptionError("untrimmed");
  }
  return undefined;
}
