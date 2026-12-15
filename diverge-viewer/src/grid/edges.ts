// The edges: every line the board can draw between two nodes, of three
// types — calls, attachments and creators.

import type { daemon } from "@diverge/sdk";
import { accountKey, away, daemonAt, daemonKey, type Model, providerAt, providerKey, toolAt, toolKey, volumeKey } from "../world/model";
import type { Snapshot } from "../world/snapshot";

/** The three types of line, in the order their lanes lie. */
export type EdgeType = "call" | "attachment" | "creator";
export const TYPES: EdgeType[] = ["call", "attachment", "creator"];

/**
 * One line between two nodes: `a` before `b` by key, the pair's fixed
 * frame; its type; and, a call's or a creator's, which end it runs
 * from — the sender, the maker.
 */
export type Edge = { a: string; b: string; type: EdgeType; from?: string };

type Creator = daemon.creator.Creator;

/** An agent's key, by its template and index, as `model` makes it. */
const agentAt = (agent: { template: string; index: number }) => `agent:${agent.template}:${agent.index}`;

/** Two keys in the pair's order. */
const ordered = (x: string, y: string): [string, string] => (x < y ? [x, y] : [y, x]);

/**
 * Every edge a snapshot holds, both of whose ends are on the board.
 *
 * The rules:
 *
 * 1. A call is every way an event pair ran (`model`'s pairs), from its
 *    sender. A mount is not a call.
 * 2. An attachment joins, once per pair and without a way:
 *    a. a tool and every agent that has it: every entry of its
 *       `agents`, whether the agent's registration declared the tool's
 *       template, its record lists it, or both — one line either way.
 *       Another daemon's tool is joined to the agents that list it the
 *       same way;
 *    b. a volume and every agent and tool that mounts it;
 *    c. a provider and what it runs: every agent `deployed` whose
 *       `provider` names it, and every tool whose run's provider names
 *       it — a run only while deployed. A provider's last deployment,
 *       its container down, draws nothing.
 *    d. a provider and every volume it holds;
 *    e. a daemon and every tool of it held here: every tool whose owner
 *       is another daemon, and whose `daemon` — its first hop — is the
 *       record's ID. The daemons further along its `route` are
 *       records on other daemons, not on this board, and draw nothing.
 * 3. A creator runs from the maker to what it made, for every agent,
 *    tool, account, provider and daemon whose `creator` is on
 *    the board: the client's account, the agent, the tool by its
 *    template and owner. A maker deleted or unlisted draws nothing.
 * 4. An edge whose two ends are one node, or with an end not on the
 *    board, is left out.
 */
export function edges(snapshot: Snapshot, made: Model): Edge[] {
  const on = new Set(made.entities.map((e) => e.key));
  const out: Edge[] = [];
  const seen = new Set<string>();
  const add = (x: string | undefined, y: string | undefined, type: EdgeType, from?: string) => {
    // Rule 4.
    if (x === undefined || y === undefined || x === y || !on.has(x) || !on.has(y)) return;
    const [a, b] = ordered(x, y);
    const id = `${type}\n${a}\n${b}\n${from ?? ""}`;
    if (seen.has(id)) return;
    seen.add(id);
    out.push(from === undefined ? { a, b, type } : { a, b, type, from });
  };
  // Rule 1.
  for (const p of made.pairs) {
    if (p.mount) continue;
    if (p.ab) add(p.a, p.b, "call", p.a);
    if (p.ba) add(p.a, p.b, "call", p.b);
  }
  // Rule 2a.
  for (const t of snapshot.tools) for (const x of t.agents ?? []) add(toolKey(t), agentAt(x.agent), "attachment");
  // Rule 2b.
  for (const v of snapshot.volumes) {
    for (const agent of v.agents ?? []) add(volumeKey(v), agentAt(agent), "attachment");
    for (const tool of v.tools ?? []) add(volumeKey(v), toolAt(tool), "attachment");
  }
  // Rule 2c.
  for (const a of snapshot.agents) if (a.deployed && a.provider) add(providerAt(a.provider.identity), agentAt(a), "attachment");
  for (const t of snapshot.tools) if (t.run) add(providerAt(t.run.provider.identity), toolKey(t), "attachment");
  // Rule 2d.
  for (const v of snapshot.volumes) add(providerAt(v.provider), volumeKey(v), "attachment");
  // Rule 2e.
  for (const t of snapshot.tools) if (away(t.owner)) add(daemonAt(t.owner.daemon.daemon), toolKey(t), "attachment");
  // Rule 3.
  const maker = (c: Creator | undefined): string | undefined => {
    if (c === undefined) return undefined;
    if (c.type === "client") return `account:${c.identity.issuer}:${c.identity.subject}`;
    if (c.type === "agent") return agentAt(c);
    return toolAt(c);
  };
  const madeBy = (key: string, c: Creator | undefined) => {
    const m = maker(c);
    add(m, key, "creator", m);
  };
  for (const a of snapshot.agents) madeBy(agentAt(a), a.creator);
  for (const t of snapshot.tools) madeBy(toolKey(t), t.creator);
  for (const a of snapshot.accounts) madeBy(accountKey(a), a.creator);
  for (const p of snapshot.providers) madeBy(providerKey(p), p.creator);
  for (const d of snapshot.daemons) madeBy(daemonKey(d), d.creator);
  return out;
}
