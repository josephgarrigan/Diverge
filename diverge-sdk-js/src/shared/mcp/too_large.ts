// The MCP error for what is over the limit.

import { MAX_VALUE_SIZE } from "../../limits.js";
import type { ErrorData } from "./error_data.js";

/**
 * What an exchange is answered with where what it carries is over
 * `MAX_VALUE_SIZE`, `what` being that: the tool's answer, the
 * arguments. The same words whoever finds it.
 */
export function tooLarge(what: string): ErrorData {
  return { code: -32603, message: `${what} is over ${MAX_VALUE_SIZE} bytes` };
}
