// What one entry of a command log holds.

import { z } from "zod";
import { Command } from "./command.js";

/**
 * One item of a command log, told apart by `type`: a command, the one
 * kind there is — `command`, its members beside the tag.
 */
export const Item = z.discriminatedUnion("type", [
  z.object({ type: z.literal("command"), ...Command.shape }),
]);
export type Item = z.infer<typeof Item>;
