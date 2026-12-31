// What the civilization answered, in words.

/** An error in a line of words: `kind: error` where it has that shape, else its JSON. */
export function errorWords(error: unknown): string {
  if (typeof error === "string") return error;
  if (error !== null && typeof error === "object") {
    const { kind, error: inner } = error as { kind?: unknown; error?: unknown };
    if (typeof kind === "string" && inner !== undefined) return `${kind}: ${typeof inner === "string" ? inner : JSON.stringify(inner)}`;
  }
  return JSON.stringify(error);
}

/** `unauthorized_with_error` in a line of words: the account's authorizer gave no answer, and why. */
export function unanswered(answer: { unauthorized_with_error: unknown }): string {
  return `this account's authorizer gave no answer: ${errorWords(answer.unauthorized_with_error)}`;
}

/** Whether an answer is the account's authorizer refusing, with a message or without. */
export function unauthorized(answer: unknown): boolean {
  return answer === "unauthorized" || (typeof answer === "object" && answer !== null && "unauthorized_with_message" in answer);
}

/** `unauthorized_with_message` in a line of words: the account's authorizer refused, and what it said. */
export function refused(answer: { unauthorized_with_message: string }): string {
  return `not authorized: ${answer.unauthorized_with_message}`;
}
