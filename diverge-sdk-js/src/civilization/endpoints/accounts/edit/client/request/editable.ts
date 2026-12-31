// The document an account's patch is applied to.

import { z } from "zod";
import { Authorizer } from "../../../../../authorizer/authorizer.js";

/**
 * The members of an account an edit may change, as one JSON
 * document: what a patch is applied to, and what its result must be
 * again — every member present, a member the patch takes away read
 * as absent or empty, and no member this type does not have. The
 * identity is the account, and is not here: another identity is
 * another account.
 */
export const Editable = z.strictObject({
  /** What the account is for, in words. `null`, none. */
  description: z.string().nullable(),
  /** What authorizes every request the account puts to the civilization: see `authorizer`. Required: a patch replaces it, and cannot take it away. */
  authorizer: Authorizer,
});
export type Editable = z.infer<typeof Editable>;
