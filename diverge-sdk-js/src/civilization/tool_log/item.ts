// What one entry of a tool's log holds.

import { z } from "zod";
import * as command_log from "../command_log/index.js";
import * as lifecycle from "../lifecycle/index.js";
import { Call } from "./call.js";
import { CallError } from "./call_error.js";
import { CallInterrupted } from "./call_interrupted.js";
import { CallResult } from "./call_result.js";
import { Error } from "./error.js";
import { Notification } from "./notification.js";
import { Read } from "./read.js";
import { ReadError } from "./read_error.js";
import { ReadInterrupted } from "./read_interrupted.js";
import { ReadResult } from "./read_result.js";

/**
 * One item of a tool's log, told apart by `type`.
 *
 * 0. `deployed`, `active`, `inactive` and `undeployed` are the run's
 *    life, kept as `lifecycle` states, in the same JSON an agent's log
 *    keeps them in: every ask falls inside a run's `deployed` …
 *    `undeployed`.
 * 1. An ask — `call` or `read` — is kept when the civilization routes it,
 *    before the tool is asked; its answer — `call_result` /
 *    `call_error`, `read_result` / `read_error` — when the tool
 *    answers, naming the ask by its `logs_index`. An ask the run went
 *    down under is answered `call_interrupted` / `read_interrupted`
 *    before the run's `inactive` and `undeployed`. Every ask is
 *    answered exactly once in the log.
 * 2. `active` is kept just before an ask while no other is in flight,
 *    `inactive` just after the answer that leaves none in flight.
 * 3. A `notification` is kept once per notification the tool sends,
 *    naming the caller whose session it was sent on.
 * 4. An `error` is the civilization's own, met keeping the tool.
 * 5. A `command` is a request the tool's own container put to the
 *    civilization, kept as `command_log` states; it moves nothing in flight.
 */
export const Item = z.discriminatedUnion("type", [
  /** The tool's container came up on a provider. */
  z.object({ type: z.literal("deployed"), ...lifecycle.Deployed.shape }),
  /** An ask came in while none was in flight. */
  z.object({ type: z.literal("active") }),
  /** The last ask in flight was answered. */
  z.object({ type: z.literal("inactive") }),
  /** The tool's container went down, and why when unexpectedly. */
  z.object({ type: z.literal("undeployed"), ...lifecycle.Undeployed.shape }),
  /** A tool call. */
  z.object({ type: z.literal("call"), ...Call.shape }),
  /** A tool call's result. */
  z.object({ type: z.literal("call_result"), ...CallResult.shape }),
  /** A tool call that failed. */
  z.object({ type: z.literal("call_error"), ...CallError.shape }),
  /** A tool call the run went down under. */
  z.object({ type: z.literal("call_interrupted"), ...CallInterrupted.shape }),
  /** A resource read. */
  z.object({ type: z.literal("read"), ...Read.shape }),
  /** A resource read's result. */
  z.object({ type: z.literal("read_result"), ...ReadResult.shape }),
  /** A resource read that failed. */
  z.object({ type: z.literal("read_error"), ...ReadError.shape }),
  /** A resource read the run went down under. */
  z.object({ type: z.literal("read_interrupted"), ...ReadInterrupted.shape }),
  /** A notification the tool sent. */
  z.object({ type: z.literal("notification"), ...Notification.shape }),
  /** An error the civilization met keeping the tool. */
  z.object({ type: z.literal("error"), ...Error.shape }),
  /** A request the tool's own container put to the civilization. */
  z.object({ type: z.literal("command"), ...command_log.Command.shape }),
]);
export type Item = z.infer<typeof Item>;
