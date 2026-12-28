// What the world shows: every account, agent, tool, provider
// and civilization, and who has sent to whom.

import type { civilization } from "@diverge/sdk";
import type { Snapshot } from "./snapshot";

/** The five kinds of entity. */
export type Kind = "account" | "agent" | "tool" | "provider" | "civilization";

/** Whose log an entity is: what the root `logs` read names. */
export type Subject = civilization.endpoints.logs.client.request.Subject;

/**
 * Whose files an entity's are: a container's — an agent's or a tool's —
 * as each family's `filetree` names it.
 */
export type Files =
  | { agent: civilization.reference.Agent }
  | { tool: civilization.reference.Tool };

/**
 * One entity: its key, its kind, the name on its plate, a longer
 * line of detail, an agent's template and index, and — a listed agent's or
 * tool's — whose log it is and
 * whose files. A provider's or a
 * civilization's `line` is the sheet's second line, where no log names it: a
 * provider's direction and where the civilization stands with it, a
 * civilization's account there and whether the civilization is connected to it. A
 * civilization's `civilization` is its record's ID: the hop a route to it takes. A
 * tool's `owner` is whose it is, which decides the shape it is drawn
 * in (`formOf`).
 */
export type Entity = { key: string; kind: Kind; label: string; detail: string; agent?: { template: string; index: number }; owner?: civilization.key.Owner; subject?: Subject; template?: Template; files?: Files; frontend?: Frontend; compartments?: Compartment[]; live?: Live; line?: string; civilization?: { id: string }; capacity?: Capacity };

/** The template a listed agent or tool was made from: whose family's it is, and its id. */
export type Template = { kind: "agent" | "tool"; id: string };

/** One of the Postgres compartments a container reaches: its own (`instance`), its template's, or its image's. */
export type Compartment = civilization.endpoints.postgres.compartments.Compartment;

/**
 * The shape an entity is drawn in: its kind, for everything but a
 * tool; for a tool, one of two, by whose it is.
 */
export type Form = Exclude<Kind, "tool"> | "template_tool" | "agent_tool";

/**
 * An entity's form.
 *
 * The rules:
 *
 * 1. Everything but a tool is drawn as its kind.
 * 2. A tool is still one kind — one chip, one section, one column, one
 *    colour — and only its shape goes by its owner: nobody's in
 *    particular (`template`), `template_tool`; one agent's own,
 *    `agent_tool`.
 * 3. A tool's owner is part of what names it, so its form never
 *    changes for its life. A tool known only from an event carries the
 *    owner its party names, and is formed the same way.
 */
export function formOf(entity: Pick<Entity, "kind" | "owner">): Form {
  // Rule 1.
  if (entity.kind !== "tool") return entity.kind;
  // Rule 2.
  const owner = entity.owner;
  return owner === undefined || owner === "template" ? "template_tool" : "agent_tool";
}

/** The kind a form is of: a tool's two forms are the one kind. */
export const kindOf = (form: Form): Kind => (form === "template_tool" || form === "agent_tool" ? "tool" : form);

/** The form a kind is shown by where one mark stands for the whole kind — a chip, a section's head: a tool's is the one nobody in particular owns. */
export const kindForm = (kind: Kind): Form => (kind === "tool" ? "template_tool" : kind);

/**
 * A provider's capacity, as its list has it now: whether the civilization
 * is connected to it; the three amounts the provider last said the
 * civilization could still use, absent until it has answered once and
 * whenever it is not connected; and which of them mean anything —
 * `offers`, by what the provider's capabilities hold out: images with a
 * Store, containers with containers.
 * A provider that states no capabilities is taken to offer both.
 */
export type Capacity = {
  connected: boolean;
  amounts?: { images_disk: number; container_memory: number; container_disk: number };
  offers: { images: boolean; containers: boolean };
};

/** Whose frontend an entity serves: a tool's, as the civilization's `frontend` names it. An agent has none. */
export type Frontend = { tool: civilization.reference.Tool };

/**
 * Whether a listed entity is live, as its list says: an agent or a
 * tool `active` (working — a loop, a call or a read in flight), an
 * account, a provider or a civilization `connected`; and when that
 * last changed.
 */
export type Live = { kind: "active" | "connected"; on: boolean; at?: string };

type Account = civilization.endpoints.accounts.list.server.response.Account;
type Agent = civilization.endpoints.agents.list.server.response.Agent;

type Tool = civilization.endpoints.tools.list.server.response.Listed;
type Provider = civilization.endpoints.providers.list.server.response.Provider;
type Civilization = civilization.endpoints.civilizations.list.server.response.Civilization;

/** Whose a tool is, as a list answers it (`key.Owner`) or as a request names it (`reference.Owner`). */
export type Owner = civilization.key.Owner | civilization.reference.Owner;

/** An agent as one string: its template and index, a name beside them left off; or, one named by name alone, that name. */
const agentId = (agent: civilization.key.Agent | civilization.reference.Agent) => ("template" in agent ? `${agent.template}:${agent.index}` : `name:${agent.name}`);

/** Whose a tool is, as one string: the agent, or `template`. */
export function ownerId(owner: Owner): string {
  return owner === "template" ? "template" : `agent:${agentId(owner.agent)}`;
}

/** The keys the lists' items are drawn under, one per kind, as `model` makes them. */
export const accountKey = (a: Account) => `account:${a.identity.issuer}:${a.identity.subject}`;
export const agentKey = (a: Agent) => `agent:${a.template}:${a.index}`;
/** A tool's key, by what names it once and for all: its template and whose it is (`ownerId`). A tool has no name and no index. */
export const toolAt = (tool: { template: string; owner: Owner }) => `tool:${tool.template}:${ownerId(tool.owner)}`;
export const toolKey = (t: Tool) => toolAt({ template: t.id, owner: t.owner });
/** A provider's key, by its identity alone: what a deployment's `provider` names it by, as its record does. */
export const providerAt = (identity: { issuer: string; subject: string }) => `provider:${identity.issuer}:${identity.subject}`;
export const providerKey = (p: Provider) => providerAt(p.identity);
/** A civilization's key, by its record's ID. */
export const civilizationAt = (id: string) => `civilization:${id}`;
export const civilizationKey = (d: Civilization) => civilizationAt(d.id);

/** An account's live state: connected. */
export const accountLive = (a: Account): Live => ({ kind: "connected", on: a.connected, at: a.last_connected });
/** An agent's or a tool's live state: active. */
export const activeLive = (x: { active: boolean; last_active?: string }): Live => ({ kind: "active", on: x.active, at: x.last_active });
/** A provider's live state: connected — a connection the civilization uses; one held open at a different version is not. */
export const providerLive = (p: Provider): Live => ({ kind: "connected", on: p.status.type === "connected" });
/** A civilization's live state: connected — the civilization has one connection or more open to it now. */
export const civilizationLive = (d: Civilization): Live => ({ kind: "connected", on: d.connections > 0 });

/** How many connections the civilization has open to a civilization now, in words: `no connections`, `1 connection`, `3 connections`. */
export const connectionsOf = (d: Civilization): string => (d.connections === 0 ? "no connections" : d.connections === 1 ? "1 connection" : `${d.connections} connections`);

/**
 * Two entities joined: `a` before `b` by key, and which ways something
 * has passed between them — `ab` from `a` to `b`, `ba` from `b` to `a`.
 */
export type Pair = { a: string; b: string; ab: boolean; ba: boolean };

/**
 * The world as entities and the pairs among them, and the image name
 * of every listed tool whose image said one, by its template's id: what
 * a tool that sent a message is called.
 */
export type Model = { entities: Entity[]; pairs: Pair[]; images: Map<string, string> };

type Party = civilization.endpoints.events.Party;

/** A tool's owner, as a request names it: the list's key, an agent's name left off. */
function ownerRef(owner: civilization.key.Owner): civilization.reference.Owner {
  if (owner === "template") return owner;
  return { agent: { template: owner.agent.template, index: owner.agent.index } };
}

/** What a tool is named: its image's name, if the image said one, else the fallback. */
const named = (snapshot: Snapshot, digest: string | undefined, fallback: string) =>
  (digest === undefined ? undefined : snapshot.names.get(digest)) ?? fallback;

/** A template and an index, as a label: the template's first eight characters. */
const short = (template: string, index: number) => `${template.slice(0, 8)} #${index}`;

/** A tool's template, as a label: its id's first eight characters. A tool has no index. */
const brief = (template: string) => template.slice(0, 8);

/** Whose a tool is, in a word or two: the agent, by its name or its template and index; or `template`. */
function whose(owner: civilization.key.Owner): string {
  if (owner === "template") return "template";
  return owner.agent.name ?? short(owner.agent.template, owner.agent.index);
}

/** The entity an event's party is, for a party no list holds. */
function partyEntity(party: Party): Entity {
  switch (party.kind) {
    case "account":
      return { key: `account:${party.issuer}:${party.subject}`, kind: "account", label: party.subject, detail: `${party.subject} at ${party.issuer}` };
    case "agent":
      return {
        key: `agent:${party.template}:${party.index}`,
        kind: "agent",
        label: short(party.template, party.index),
        detail: `${party.template} #${party.index}`,
        agent: { template: party.template, index: party.index },
      };
    case "tool":
      return { key: toolAt(party), kind: "tool", label: brief(party.template), detail: `${party.template} · ${whose(party.owner)}`, owner: party.owner };
  }
}

/**
 * The entity a listed tool is.
 *
 * The rules:
 *
 * 1. It is named by its image's name (`imageNames`) where the image
 *    said one, else by its template's first eight characters. Nothing
 *    of its run names it: a name does not change as a tool starts and
 *    stops.
 * 2. Its log is the `tool` subject of its template and its owner:
 *    every call and read the civilization routed into it.
 * 3. It has files — its container's — and, where its image declares
 *    one, a frontend.
 * 4. It carries its owner, which its shape goes by (`formOf`).
 * 5. It names the Postgres compartments it reaches: its own where an
 *    agent owns it (a tool nobody in particular owns has none), its
 *    template's, and its image's.
 */
function toolEntity(snapshot: Snapshot, tool: Tool): Entity {
  const reference = { template: tool.id, owner: ownerRef(tool.owner) };
  // Rule 1.
  const image = tool.template.image;
  const label = named(snapshot, image.digest, brief(tool.id));
  // Rule 2.
  const subject: Subject = { type: "tool", ...reference };
  const detail = `${label} — ${tool.id} · ${whose(tool.owner)}`;
  // Rule 3.
  const frontend = snapshot.frontends.has(image.digest) ? { tool: reference } : undefined;
  // Rule 5.
  const compartments: Compartment[] = [];
  if (reference.owner !== "template") compartments.push({ instance: { tool: { template: tool.id, owner: { agent: reference.owner.agent } } } });
  compartments.push({ template: { kind: "tool", template: tool.id } });
  compartments.push({ image: { digest: image.digest } });
  return { key: toolKey(tool), kind: "tool", label, detail, owner: tool.owner, subject, template: { kind: "tool", id: tool.id }, files: { tool: reference }, frontend, compartments };
}

/** Where the civilization stands with a provider, in a word or two. */
const STANDING: Record<Provider["status"]["type"], string> = { disconnected: "disconnected", connected: "connected", different_version: "a different version" };

/**
 * The entity a provider is — the record the civilization keeps of one: named
 * by its description, else by its subject; its line its direction —
 * outgoing to its address, or incoming — and where the civilization stands
 * with it. It has no log, no files and no container of its own; what
 * it has is its `capacity`.
 */
function providerEntity(p: Provider): Entity {
  const { issuer, subject } = p.identity;
  const way = p.direction === "outgoing" ? `outgoing to ${p.address}` : "incoming";
  const line = `${way} · ${STANDING[p.status.type]}`;
  const said = "info" in p.status ? p.status.info.capabilities : undefined;
  const offers = said
    ? {
        images: said.images?.store === true,
        containers: said.containers !== undefined,
      }
    : { images: true, containers: true };
  const capacity: Capacity = { connected: p.status.type === "connected", amounts: p.capacity, offers };
  return { key: providerKey(p), kind: "provider", label: p.description || subject, detail: `${issuer} ${subject} — ${line}`, line, capacity };
}

/**
 * The entity a civilization is — the record the civilization keeps of one
 * account of ours on another civilization: named by its description, else by
 * the remote's subject; its line our account there and how many
 * connections the civilization has open to it; its record's ID, which a route to it
 * takes. It has no log, no files and no container here.
 */
function civilizationEntity(d: Civilization): Entity {
  const { issuer, subject } = d.civilization;
  const line = `as ${d.identity.subject} · ${connectionsOf(d)}`;
  return { key: civilizationKey(d), kind: "civilization", label: d.description || subject, detail: `${issuer} ${subject} — ${line}`, line, civilization: { id: d.id } };
}

/**
 * The model a snapshot makes.
 *
 * The rules:
 *
 * 1. Every listed account, agent and tool is an entity, linked or not,
 *    with its live state (`Live`). A tool is named by its image's name
 *    (`imageNames`) where the image said one (`toolEntity`); each
 *    carries whose log it is (`Subject`), and whose files (`Files`).
 * 2. An event's party that no list holds is an entity too, made from
 *    the event, and carries no subject: its log is not asked for.
 * 3. Every event joins its sender to its receiver, that way. An event
 *    whose sender is its receiver joins nothing.
 * 4. All the events between two entities, either way, are one pair,
 *    which says which ways they ran.
 * 5. Every listed provider is an entity, with its live state —
 *    connected — and no subject, files or container (`providerEntity`).
 * 6. Every listed civilization is an entity, with its live state —
 *    connected — its record's ID, and no subject, files or container
 *    (`civilizationEntity`).
 */
export function model(snapshot: Snapshot): Model {
  const entities = new Map<string, Entity>();
  const put = (e: Entity) => {
    if (!entities.has(e.key)) entities.set(e.key, e);
  };
  // Rule 1.
  for (const a of snapshot.accounts) {
    const { issuer, subject } = a.identity;
    const of: Subject = { type: "account", issuer, subject };
    put({ key: accountKey(a), kind: "account", label: subject, detail: `${subject} at ${issuer}${a.admin ? " — admin" : ""}`, subject: of, live: accountLive(a) });
  }
  const agentImages = new Map(snapshot.agentTemplates.map((listed) => [listed.id, listed.template.image.digest]));
  for (const a of snapshot.agents) {
    const label = a.name ?? short(a.template, a.index);
    const agent = { template: a.template, index: a.index };
    // The Postgres compartments it reaches: its own, its template's, and its image's.
    const digest = agentImages.get(a.template);
    const compartments: Compartment[] = [{ instance: { agent } }, { template: { kind: "agent", template: a.template } }, ...(digest === undefined ? [] : [{ image: { digest } }])];
    put({ key: agentKey(a), kind: "agent", label, detail: `${label} — ${a.template} #${a.index}`, agent, subject: { type: "agent", ...agent }, template: { kind: "agent", id: a.template }, files: { agent }, compartments, live: activeLive(a) });
  }
  for (const tool of snapshot.tools) put({ ...toolEntity(snapshot, tool), live: activeLive(tool) });
  // Rule 5.
  for (const p of snapshot.providers) put({ ...providerEntity(p), live: providerLive(p) });
  // Rule 6.
  for (const d of snapshot.civilizations) put({ ...civilizationEntity(d), live: civilizationLive(d) });
  // Rules 2 to 4.
  const pairs = new Map<string, Pair>();
  for (const event of snapshot.events) {
    const from = partyEntity(event.sender);
    const to = partyEntity(event.receiver);
    put(from);
    put(to);
    if (from.key === to.key) continue;
    const [a, b] = from.key < to.key ? [from.key, to.key] : [to.key, from.key];
    const id = `${a}\n${b}`;
    const pair = pairs.get(id) ?? { a, b, ab: false, ba: false };
    if (from.key === a) pair.ab = true;
    else pair.ba = true;
    pairs.set(id, pair);
  }
  const images = new Map<string, string>();
  for (const tool of snapshot.tools) {
    const name = snapshot.names.get(tool.template.image.digest);
    if (name !== undefined) images.set(tool.id, name);
  }
  return { entities: [...entities.values()], pairs: [...pairs.values()], images };
}
