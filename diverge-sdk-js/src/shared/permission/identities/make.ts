// What brings an identity to the civilization.

import { z } from "zod";

/**
 * The actions over identities that make one where there was none, which a grant holds or does not and judges by nothing else.
 * Snake case on the wire: `"login"`.
 *
 * - `login`: Sign in an identity the civilization does not have yet, as `identities.login` does.
 */
export const Make = z.enum(["login"]);
export type Make = z.infer<typeof Make>;
