// The tab a link opens.

import { z } from "zod";

/** One tab of a thing, by the word a link writes: rule 4. */
export const Tab = z.enum(["logs", "filesystem", "console", "frontend"]);
export type Tab = z.infer<typeof Tab>;
