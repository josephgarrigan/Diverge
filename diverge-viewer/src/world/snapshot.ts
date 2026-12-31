// The civilization as it stands now: the eight lists the world is drawn
// from, each read once to its `listed` and no further, and the names
// of the agents' and tools' images.

import { civilization, shared } from "@diverge/sdk";
import { handle } from "../lib/wire";
import { unauthorized } from "../lib/words";
import { imageInfo } from "./names";

type Account = civilization.endpoints.accounts.list.server.response.Account;
type Agent = civilization.endpoints.agents.list.server.response.Agent;
type Tool = civilization.endpoints.tools.list.server.response.Listed;
type AgentTemplate = civilization.endpoints.agents.templates.list.server.response.Listed;
type Event = civilization.endpoints.events.Event;
type Provider = civilization.endpoints.providers.list.server.response.Provider;
type Civilization = civilization.endpoints.civilizations.list.server.response.Civilization;

/**
 * The eight lists, the names of those the account may not read, and
 * what each tool's image calls itself, by digest (see `imageNames`).
 */
export type Snapshot = {
  accounts: Account[];
  agents: Agent[];
  /** The tools, each with the template it was made from. */
  tools: Tool[];
  /** The agent templates: what each agent runs. */
  agentTemplates: AgentTemplate[];
  events: Event[];
  /** The providers: the records the civilization keeps of those it works with, and where it stands with each. */
  providers: Provider[];
  /** The civilizations: the records the civilization keeps of our accounts on other civilizations, and whether it is connected to each. */
  civilizations: Civilization[];
  unauthorized: string[];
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
type Read<T> = { items: T[]; unauthorized: boolean };

/** A list that failed, by the civilization's word. */
export class ListFailed extends Error {
  constructor(list: string) {
    super(`the civilization failed to list the ${list}`);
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
 * 2. `unauthorized`, with a message or without, is an empty list that says so.
 * 3. `error` is `ListFailed`.
 * 4. A stream that finishes before `listed` is the listing as it got.
 */
async function once<T, F>(spec: Spec<T, F>): Promise<Read<T>> {
  const listing = new shared.listing.Listing<T>(spec.key);
  const [stream, cancel] = await spec.open();
  for await (const frame of stream) {
    if (unauthorized(frame)) return { items: [], unauthorized: true };
    const change = spec.change(frame);
    if (change === null) throw new ListFailed(spec.name);
    if (change.kind === "listed") {
      await cancel.cancel();
      break;
    }
    listing.push(change);
  }
  return { items: listing.items, unauthorized: false };
}

const accounts = civilization.endpoints.accounts.list;
const agents = civilization.endpoints.agents.list;
const tools = civilization.endpoints.tools.list;
const events = civilization.endpoints.events.list;
const agentTemplates = civilization.endpoints.agents.templates.list;
const providers = civilization.endpoints.providers.list;
const civilizations = civilization.endpoints.civilizations.list;

/**
 * The eight lists, read at once side by side, then the names of the
 * images the agents and tools run: an agent's from its template, a
 * tool's from the template its list item carries.
 * Throws when the civilization cannot be reached.
 */
export async function snapshot(): Promise<Snapshot> {
  const [a, g, t, e, q, r, m] = await Promise.all([
    once({ name: "accounts", open: () => accounts.client.execute(handle, {}), key: accounts.server.response.key, change: accounts.server.response.change }),
    once({ name: "agents", open: () => agents.client.execute(handle, {}), key: agents.server.response.key, change: agents.server.response.change }),
    once({ name: "tools", open: () => tools.client.execute(handle, { arguments: false }), key: tools.server.response.key, change: tools.server.response.change }),
    once({ name: "events", open: () => events.client.execute(handle, {}), key: civilization.endpoints.events.key, change: events.server.response.change }),
    once({ name: "agent templates", open: () => agentTemplates.client.execute(handle, { arguments: false }), key: agentTemplates.server.response.key, change: agentTemplates.server.response.change }),
    once({ name: "providers", open: () => providers.client.execute(handle, {}), key: providers.server.response.key, change: providers.server.response.change }),
    once({ name: "civilizations", open: () => civilizations.client.execute(handle, {}), key: civilizations.server.response.key, change: civilizations.server.response.change }),
  ]);
  const named: [string, Read<unknown>][] = [["accounts", a], ["agents", g], ["tools", t], ["events", e], ["agent templates", q], ["providers", r], ["civilizations", m]];
  const images = [...q.items.map((listed) => listed.template.image), ...t.items.map((tool) => tool.template.image)];
  const info = await imageInfo(images, []);
  return {
    accounts: a.items,
    agents: g.items,
    tools: t.items,
    agentTemplates: q.items,
    events: e.items,
    providers: r.items,
    civilizations: m.items,
    unauthorized: named.filter(([, read]) => read.unauthorized).map(([name]) => name),
    names: new Map([...info].map(([digest, image]) => [digest, image.name])),
    frontends: new Set([...info].filter(([, image]) => image.frontend).map(([digest]) => digest)),
  };
}
