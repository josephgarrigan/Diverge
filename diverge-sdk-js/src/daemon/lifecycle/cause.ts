// What brought a run's container up.

import { z } from "zod";

/**
 * What deployed a run, as its `deployed` says. Exactly one per deploy:
 * the one thing that found the container down and started it. What
 * uses the container after that is not told here. Snake case on the
 * wire.
 *
 * An agent's run is deployed by a `message`, a `connect`, a
 * `dependency_tool`, a `create` or a `restart` of an eager agent's, or
 * one of the six requests into its container: a download, an upload, a
 * transfer, a file tree, a command, a terminal. A tool's run is
 * deployed by a `registration`, an `agent_deployed`, an
 * `agent_active`, an `attachment`, a `restart`, a `connect` or one of
 * the eight requests into its container: those six, a `frontend`
 * request and an `api` request.
 *
 * - `message`: a message for the agent, which starts a loop. An
 *   agent's alone.
 * - `connect`: a connect scope: on an agent's and on a tool's, the
 *   scope's opening; and, of a tool an agent is served, an exchange
 *   run as the agent on an agent's connect scope that found the tool
 *   down.
 * - `registration`: an agent's container started and its program
 *   declared the tool at its registration. A tool's alone.
 * - `agent_deployed`: an agent the tool is served to was deployed:
 *   every tool an agent is served is deployed with it. A tool's the
 *   agent's record lists, another daemon's among them; one the
 *   agent's program declared is a `registration`, whether or not the
 *   record lists it too.
 * - `agent_active`: a tool an agent is served had gone down while
 *   the agent's container stayed up, and was brought back for the
 *   agent: before a message was delivered to it, or by an exchange
 *   of its own container that found the tool down. A tool's alone.
 * - `attachment`: an agent came to have the tool: an eager tool an
 *   agent now declares or lists, or any tool listed on an agent while
 *   that agent's container runs. A tool's alone.
 * - `restart`: an eager agent, or an eager tool that is still held,
 *   was started again: after its container ended, or at the daemon's
 *   start.
 * - `create`: an eager agent was made, and its container started with
 *   it. An agent's alone.
 * - `dependency_tool`: a tool of the agent's that mounts the agent's
 *   files was deployed while the agent's container was down. An
 *   agent's alone. On the wire `dependency_tool`, the word it had
 *   when only a tool the agent's program declared could mount them.
 * - `download`, `upload`, `transfer`, `filetree`, `exec`, `terminal`:
 *   that request into the container.
 * - `frontend`: a request to the frontend the tool's program serves. A
 *   tool's alone: an agent's program serves none.
 * - `api`: a request to the API the tool's program serves. A tool's
 *   alone.
 */
export const Cause = z.enum([
  "message",
  "connect",
  "registration",
  "agent_deployed",
  "agent_active",
  "attachment",
  "restart",
  "create",
  "dependency_tool",
  "download",
  "upload",
  "transfer",
  "filetree",
  "exec",
  "terminal",
  "frontend",
  "api",
]);
export type Cause = z.infer<typeof Cause>;
