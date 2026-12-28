// A request the agent's container put to the civilization, as the log
// keeps it.

import { z } from "zod";
import * as command_log from "../command_log/index.js";

/** `Command`'s discriminator: always `command`. */
export const CommandType = z.literal("command");
export type CommandType = z.infer<typeof CommandType>;

/**
 * One request the agent's own container put to the civilization, over its
 * civilization connection, under the permissions its program declared.
 * `type` is the string `command`, and the command's members — its
 * path, its body, whether it was let through — lie beside it: see
 * `command_log.Command`, and `command_log` for the rules it is kept
 * by. It moves nothing in the run's life: a command makes the agent
 * neither active nor inactive.
 */
export const Command = z.object({
  /** Always `command`. */
  type: CommandType,
  ...command_log.Command.shape,
});
export type Command = z.infer<typeof Command>;
