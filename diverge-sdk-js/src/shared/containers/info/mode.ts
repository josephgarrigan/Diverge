// How an agent or a tool is kept running.

import { z } from "zod";

/**
 * Lazy or eager: how every agent or tool made from an image is kept
 * running, as the image itself says. Every document states one — an
 * agent's and a tool's — and none leaves it out: it is what the program is built to be, and
 * no template and no declaration says another. Snake case on the
 * wire: `"lazy"`, `"eager"`.
 *
 * - `lazy`: run while anything holds it, stopped the caller's idle
 *   time after the last hold leaves.
 * - `eager`: an agent, kept running for as long as it is; a tool, held
 *   as a lazy tool is, and as well by any agent that has it, running
 *   or not, and by any connect scope open on it.
 *
 * A lazy agent runs while something holds it: its container is
 * started for the first thing that uses it — a message, a connect, a
 * file operation, a run its own program asks for — and stopped once
 * the caller's idle time has passed with nothing holding it.
 *
 * An eager agent is kept running: its container is held for as long
 * as the agent is, started when the agent is made, started again
 * whenever its run ends, and started at every start of the caller's.
 * The idle time never stops it. Whether it is active is its runs' to
 * say, as a lazy agent's: a run its own program asks for, with nothing
 * given it, is how it works on its own.
 *
 * A lazy tool runs while something holds it: its container is started
 * for the first thing that uses it and stopped once the caller's idle
 * time has passed with nothing holding it. What holds a tool, of
 * either mode and either scope: an agent it is served to being
 * started, having a message on its way or being active, an exchange
 * in flight into it, a hold asked for over a connect scope open on it,
 * a file operation, a
 * command, a terminal, a frontend request or an API request in
 * progress on it, and any scope its own program has open on the
 * caller. Every tool an agent is served, of either scope, is
 * deployed, besides, when the agent's container starts, and is then
 * held and stopped as any tool is.
 *
 * A connect scope open on a lazy tool holds nothing by itself: the
 * tool is stopped with one open, and an exchange or a hold on the
 * scope starts it again.
 *
 * A tool whose container ends unasked while an agent holds it — or a
 * hold asked for over a connect scope does — is started again at
 * once, and a start that fails is tried again after a pause, until
 * the tool is up or nothing of the two holds it.
 *
 * An eager tool is held by the agents that have it as well: its
 * container is held, besides, for as long as any agent has the tool —
 * its program declaring the tool's template, or its record listing it
 * — whether or not that agent runs: started when an agent first comes
 * to have it, started again whenever its run ends, and started at
 * every start of the caller's while an agent has it. A connect scope
 * open on it has it as an agent does, and holds it the same way for
 * as long as the scope is open. It serves no
 * agent's run in particular, so no run's end is its end.
 */
export const Mode = z.enum(["lazy", "eager"]);
export type Mode = z.infer<typeof Mode>;
