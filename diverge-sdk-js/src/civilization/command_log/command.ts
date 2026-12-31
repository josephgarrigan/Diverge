// One request a requester put to the civilization, as its log keeps it.

import { z } from "zod";
import { Error } from "../../shared/error.js";
import { Authorizer } from "../authorizer/authorizer.js";

/**
 * One request: where it went, what it said, what it was put to, and
 * whether it was authorized. See the rules in `command_log`.
 */
export const Command = z.object({
  /** The request's path, as the civilization names it: `agents/message`, `agents/templates/create`, `logs/list`. */
  path: z.string(),
  /** The request's body as sent, but that the `arguments` of a template made by `agents/templates/create` or `tools/templates/create` are replaced. */
  request: z.json(),
  /** What it was put to: the account's own authorizer, or that of the template the container was made from. For an administrator `"admin"`, whatever the account names. */
  authorizer: Authorizer,
  /** Whether it was authorized: `false` exactly when it was not let through. */
  authorized: z.boolean(),
  /** Why the authorizer gave no answer, the requester having left before it did included. Absent when it gave one. */
  authorizer_error: Error.optional(),
  /** What the authorizer said with its refusal. Absent when it said nothing more, or did not refuse. */
  authorizer_message: z.string().optional(),
});
export type Command = z.infer<typeof Command>;
