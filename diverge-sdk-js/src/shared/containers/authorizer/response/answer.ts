// The program's answer.

import { z } from "zod";

/** What the program says: `{"authorized":true}`, `{"authorized":false}`, or `{"authorized":false,"message":"…"}`. The body of its `2xx`. */
export const Answer = z.object({
  /** Whether the request may be served. */
  authorized: z.boolean(),
  /** What the requester is told with a refusal: what it may do instead, say. Read only where `authorized` is `false`. */
  message: z.string().nullish().transform((message) => message ?? undefined).optional(),
});
export type Answer = z.infer<typeof Answer>;
