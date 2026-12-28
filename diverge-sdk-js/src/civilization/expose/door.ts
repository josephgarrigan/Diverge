// Which of a tool program's two doors is exposed.

import { z } from "zod";

/** One of a tool program's two doors: its frontend, beneath `/frontend`, or its API, beneath `/api`. */
export const Door = z.enum(["frontend", "api"]);
export type Door = z.infer<typeof Door>;
