// The daemon as it stands now: the eight lists the world is drawn
// from, each read once to its `listed` and no further, and the names
// of the agents' and tools' images.

import { daemon, shared } from "@diverge/sdk";
import { handle } from "../lib/wire";
import { imageInfo } from "./names";

type Account = daemon.endpoints.accounts.list.server.response.Account;
type Agent = daemon.endpoints.agents.list.server.response.Agent;
type Tool = daemon.endpoints.tools.list.server.response.Listed;
type AgentTemplate = daemon.endpoints.agents.templates.list.server.response.Listed;
type Event = daemon.endpoints.events.Event;
type Volume = daemon.endpoints.volumes.list.server.response.Volume;
type Provider = daemon.endpoints.providers.list.server.response.Provider;
type Daemon = daemon.endpoints.daemons.list.server.response.Daemon;

/**
 * The eight lists, the names of those the account may not read, and
 * what each tool's image calls itself, by digest (see `imageNames`).
 */
export type Snapshot = {
  accounts: Account[];
  agents: Agent[];
  /** The tools: this daemon's, each with the template it was made from, and other daemons', held here, which carry none. */
  tools: Tool[];
  /** The agent templates: what each agent runs. */
  agentTemplates: AgentTemplate[];
  events: Event[];
  volumes: Volume[];
  /** The providers: the records the daemon keeps of those it works with, and where it stands with each. */
  providers: Provider[];
  /** The daemons: the records the daemon keeps of our accounts on other daemons, and whether it is connected to each. */
  daemons: Daemon[];
  forbidden: string[];
  names: Map<string, string>;
  /** The digests of the images whose `/.diverge/DIVERGE.md` declares a frontend. */
  frontends: Set<string>;
};

/** How one list is opened, told apart and folded. */
type Spec<T, F> = {
  name: string;
  open: () => Promise<[AsyncIterable<F>, { cancel(): Promise<void> }]>;
  key: shared.listing.Keyed<T>;
  change: (frame: F) => shared.listing.Change<T> | null;
};

/** What one list read once came to. */
type Read<T> = { items: T[]; forbidden: boolean };

/** A list that failed, by the daemon's word. */
export class ListFailed extends Error {
  constructor(list: string) {
    super(`the daemon failed to list the ${list}`);
    this.name = "ListFailed";
  }
}

/**
 * One list, read once.
 *
 * The rules:
 *
 * 1. Every frame is folded into the listing until `listed`, at which
 *    the scope is cancelled and the listing is the answer.
 * 2. `forbidden` is an empty list that says so.
 * 3. `error` is `ListFailed`.
 * 4. A stream that finishes before `listed` is the listing as it got.
 */
async function once<T, F>(spec: Spec<T, F>): Promise<Read<T>> {
  const listing = new shared.listing.Listing<T>(spec.key);
  const [stream, cancel] = await spec.open();
  for await (const frame of stream) {
    if (frame === "forbidden") return { items: [], forbidden: true };
    const change = spec.change(frame);
    if (change === null) throw new ListFailed(spec.name);
    if (change.kind === "listed") {
      await cancel.cancel();
      break;
    }
    listing.push(change);
  }
  return { items: listing.items, forbidden: false };
}

const accounts = daemon.endpoints.accounts.list;
const agents = daemon.endpoints.agents.list;
const tools = daemon.endpoints.tools.list;
const events = daemon.endpoints.events.list;
const volumes = daemon.endpoints.volumes.list;
const agentTemplates = daemon.endpoints.agents.templates.list;
const providers = daemon.endpoints.providers.list;
const daemons = daemon.endpoints.daemons.list;

/**
 * The eight lists, read at once side by side, then the names of the
 * images the agents and tools run: an agent's from its template, a
 * tool's from the template its list item carries. Another daemon's
 * tool's image is that daemon's and is not asked.
 * Throws when the daemon cannot be reached.
 */
export async function snapshot(): Promise<Snapshot> {
  const [a, g, t, e, v, q, r, m] = await Promise.all([
    once({ name: "accounts", open: () => accounts.client.execute(handle, {}), key: accounts.server.response.key, change: accounts.server.response.change }),
    once({ name: "agents", open: () => agents.client.execute(handle, {}), key: agents.server.response.key, change: agents.server.response.change }),
    once({ name: "tools", open: () => tools.client.execute(handle, { arguments: false }), key: tools.server.response.key, change: tools.server.response.change }),
    once({ name: "events", open: () => events.client.execute(handle, {}), key: daemon.endpoints.events.key, change: events.server.response.change }),
    once({ name: "volumes", open: () => volumes.client.execute(handle, {}), key: volumes.server.response.key, change: volumes.server.response.change }),
    once({ name: "agent templates", open: () => agentTemplates.client.execute(handle, { arguments: false }), key: agentTemplates.server.response.key, change: agentTemplates.server.response.change }),
    once({ name: "providers", open: () => providers.client.execute(handle, {}), key: providers.server.response.key, change: providers.server.response.change }),
    once({ name: "daemons", open: () => daemons.client.execute(handle, {}), key: daemons.server.response.key, change: daemons.server.response.change }),
  ]);
  const named: [string, Read<unknown>][] = [["accounts", a], ["agents", g], ["tools", t], ["events", e], ["volumes", v], ["agent templates", q], ["providers", r], ["daemons", m]];
  const images = [...q.items.map((listed) => listed.template.image), ...t.items.flatMap((tool) => (tool.template ? [tool.template.image] : []))];
  const info = await imageInfo(images, []);
  return {
    accounts: a.items,
    agents: g.items,
    tools: t.items,
    agentTemplates: q.items,
    events: e.items,
    volumes: v.items,
    providers: r.items,
    daemons: m.items,
    forbidden: named.filter(([, read]) => read.forbidden).map(([name]) => name),
    names: new Map([...info].map(([digest, image]) => [digest, image.name])),
    frontends: new Set([...info].filter(([, image]) => image.frontend).map(([digest]) => digest)),
  };
}
