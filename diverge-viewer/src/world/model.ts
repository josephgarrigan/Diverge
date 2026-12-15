// What the world shows: every account, agent, tool, volume, provider
// and daemon, and who has sent to whom.

import { type daemon, provider } from "@diverge/sdk";
import type { Snapshot } from "./snapshot";

/** The six kinds of entity. */
export type Kind = "account" | "agent" | "tool" | "volume" | "provider" | "daemon";

/** Whose log an entity is: what the root `logs` read names. */
export type Subject = daemon.endpoints.logs.client.request.Subject;

/**
 * Whose files an entity's are: a container's — an agent's, a tool's —
 * or a volume's, as each family's `filetree` names it.
 */
export type Files =
  | { agent: daemon.reference.Agent }
  | { tool: daemon.reference.Tool }
  | { volume: daemon.reference.Volume };

/**
 * One entity: its key, its kind, the name on its plate, a longer
 * line of detail, an agent's template and index, and — a listed agent's or
 * tool's — whose log it is, and — a listed agent's, a tool's of this
 * daemon or a volume's — whose files. Another daemon's tool's files
 * are that daemon's, and none are here. A provider's or a
 * daemon's `line` is the sheet's second line, where no log names it: a
 * provider's direction and where the daemon stands with it, a
 * daemon's account there and whether the daemon is connected to it. A
 * daemon's `daemon` is its record's ID: the hop a route to it takes. A
 * tool's `owner` is whose it is, which decides the shape it is drawn
 * in (`formOf`).
 */
export type Entity = { key: string; kind: Kind; label: string; detail: string; agent?: { template: string; index: number }; owner?: daemon.key.Owner; subject?: Subject; files?: Files; frontend?: Frontend; live?: Live; line?: string; daemon?: { id: string }; capacity?: Capacity };

/**
 * The shape an entity is drawn in: its kind, for everything but a
 * tool; for a tool, one of three, by whose it is.
 */
export type Form = Exclude<Kind, "tool"> | "template_tool" | "agent_tool" | "daemon_tool";

/**
 * An entity's form.
 *
 * The rules:
 *
 * 1. Everything but a tool is drawn as its kind.
 * 2. A tool is still one kind — one chip, one section, one column, one
 *    colour — and only its shape goes by its owner: nobody's in
 *    particular (`template`), `template_tool`; one agent's own,
 *    `agent_tool`; another daemon's, `daemon_tool`.
 * 3. A tool's owner is part of what names it, so its form never
 *    changes for its life. A tool known only from an event carries the
 *    owner its party names, and is formed the same way.
 */
export function formOf(entity: Pick<Entity, "kind" | "owner">): Form {
  // Rule 1.
  if (entity.kind !== "tool") return entity.kind;
  // Rule 2.
  const owner = entity.owner;
  if (owner === undefined || owner === "template") return "template_tool";
  return away(owner) ? "daemon_tool" : "agent_tool";
}

/** The kind a form is of: a tool's three forms are the one kind. */
export const kindOf = (form: Form): Kind => (form === "template_tool" || form === "agent_tool" || form === "daemon_tool" ? "tool" : form);

/** The form a kind is shown by where one mark stands for the whole kind — a chip, a section's head: a tool's is the one nobody in particular owns. */
export const kindForm = (kind: Kind): Form => (kind === "tool" ? "template_tool" : kind);

/**
 * A provider's capacity, as its list has it now: whether the daemon
 * is connected to it; the four amounts the provider last said the
 * daemon could still use, absent until it has answered once and
 * whenever it is not connected; and which of them mean anything —
 * `offers`, by what the provider's capabilities hold out: volumes
 * with a volume mode, images with a Store, containers with containers,
 * fuse with an ephemeral volume's FUSE serve.
 * A provider that states no capabilities is taken to offer all four.
 */
export type Capacity = {
  connected: boolean;
  amounts?: { volumes_disk: number; images_disk: number; container_memory: number; container_disk: number; fuse_disk: number };
  offers: { volumes: boolean; images: boolean; containers: boolean; fuse: boolean };
};

/** Whose frontend an entity serves: a tool's, as the daemon's `frontend` names it. An agent has none. */
export type Frontend = { tool: daemon.reference.Tool };

/**
 * Whether a listed entity is live, as its list says: an agent or a
 * tool `active` (working — a loop, a call or a read in flight), an
 * account, a provider or a daemon `connected`; and when that
 * last changed.
 */
export type Live = { kind: "active" | "connected"; on: boolean; at?: string };

type Account = daemon.endpoints.accounts.list.server.response.Account;
type Agent = daemon.endpoints.agents.list.server.response.Agent;
type Tool = daemon.endpoints.tools.list.server.response.Listed;
type Provider = daemon.endpoints.providers.list.server.response.Provider;
type Daemon = daemon.endpoints.daemons.list.server.response.Daemon;

/** Whose a tool is, as a list answers it (`key.Owner`) or as a request names it (`reference.Owner`). */
export type Owner = daemon.key.Owner | daemon.reference.Owner;

/** An agent as one string: its template and index, a name beside them left off; or, one named by name alone, that name. */
const agentId = (agent: daemon.key.Agent | daemon.reference.Agent) => ("template" in agent ? `${agent.template}:${agent.index}` : `name:${agent.name}`);

/**
 * Whose a tool is, as one string: the agent, `template`, or the other
 * daemon — its ID, each daemon of the way beyond it after a `.`, and
 * the agent the tool is for there, nothing where it is nobody's in
 * particular. A route absent is the empty one it is.
 */
export function ownerId(owner: Owner): string {
  if (owner === "template") return "template";
  if ("agent" in owner) return `agent:${agentId(owner.agent)}`;
  const { daemon, route, agent } = owner.daemon;
  return `daemon:${[daemon, ...(route ?? [])].join(".")}:${agent === undefined ? "" : agentId(agent)}`;
}

/** Whether the tool is another daemon's: one that daemon runs, held here over its connect. */
export const away = (owner: Owner): owner is { daemon: daemon.reference.Remote } => owner !== "template" && "daemon" in owner;

/** The keys the lists' items are drawn under, one per kind, as `model` makes them. */
export const accountKey = (a: Account) => `account:${a.identity.issuer}:${a.identity.subject}`;
export const agentKey = (a: Agent) => `agent:${a.template}:${a.index}`;
/** A tool's key, by what names it once and for all: its template and whose it is (`ownerId`). A tool has no name and no index. */
export const toolAt = (tool: { template: string; owner: Owner }) => `tool:${tool.template}:${ownerId(tool.owner)}`;
export const toolKey = (t: Tool) => toolAt({ template: t.id, owner: t.owner });
export const volumeKey = (v: Volume) => `volume:${v.provider.issuer}:${v.provider.subject}:${v.name}`;
/** A provider's key, by its identity alone: what a deployment's `provider` names it by, as its record does. */
export const providerAt = (identity: { issuer: string; subject: string }) => `provider:${identity.issuer}:${identity.subject}`;
export const providerKey = (p: Provider) => providerAt(p.identity);
/** A daemon's key, by its record's ID: what the owner of another daemon's tool names it by. */
export const daemonAt = (id: string) => `daemon:${id}`;
export const daemonKey = (d: Daemon) => daemonAt(d.id);

/** An account's live state: connected. */
export const accountLive = (a: Account): Live => ({ kind: "connected", on: a.connected, at: a.last_connected });
/** An agent's or a tool's live state: active. */
export const activeLive = (x: { active: boolean; last_active?: string }): Live => ({ kind: "active", on: x.active, at: x.last_active });
/** A provider's live state: connected — a connection the daemon uses; one held open at a different version is not. */
export const providerLive = (p: Provider): Live => ({ kind: "connected", on: p.status.type === "connected" });
/** A daemon's live state: connected — the daemon holds a connection to it now. */
export const daemonLive = (d: Daemon): Live => ({ kind: "connected", on: d.connected });

/**
 * Two entities joined: `a` before `b` by key, and which ways something
 * has passed between them — `ab` from `a` to `b`, `ba` from `b` to `a`.
 */
export type Pair = { a: string; b: string; ab: boolean; ba: boolean; mount?: boolean };

/**
 * The world as entities and the pairs among them, and the image name
 * of every listed tool whose image said one, by its template's id: what
 * a tool that sent a message is called.
 */
export type Model = { entities: Entity[]; pairs: Pair[]; images: Map<string, string> };

type Party = daemon.endpoints.events.Party;
type Volume = daemon.endpoints.volumes.list.server.response.Volume;

/** A tool's owner, as a request names it: the list's key, an agent's name left off. */
function ownerRef(owner: daemon.key.Owner): daemon.reference.Owner {
  if (owner === "template" || away(owner)) return owner;
  return { agent: { template: owner.agent.template, index: owner.agent.index } };
}

/** What a tool is named: its image's name, if the image said one, else the fallback. */
const named = (snapshot: Snapshot, digest: string | undefined, fallback: string) =>
  (digest === undefined ? undefined : snapshot.names.get(digest)) ?? fallback;

/** A template and an index, as a label: the template's first eight characters. */
const short = (template: string, index: number) => `${template.slice(0, 8)} #${index}`;

/** A tool's template, as a label: its id's first eight characters. A tool has no index. */
const brief = (template: string) => template.slice(0, 8);

/** Whose a tool is, in a word or two: the agent, by its name or its template and index; `template`; or the daemon it is from. */
function whose(owner: daemon.key.Owner): string {
  if (owner === "template") return "template";
  if (away(owner)) return `from ${owner.daemon.daemon}`;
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
 *    said one, else by its template's first eight characters. Another
 *    daemon's tool has no image here, and is named by those characters.
 *    Nothing of its run names it: a name does not change as a tool
 *    starts and stops.
 * 2. Its log is the `tool` subject of its template and its owner,
 *    another daemon's tool's too: every call and read this daemon
 *    routed into it.
 * 3. A tool of this daemon has files — its container's — and, where
 *    its image declares one, a frontend. Another daemon's has neither:
 *    its image, its files and its container are that daemon's.
 * 4. It carries its owner, which its shape goes by (`formOf`).
 */
function toolEntity(snapshot: Snapshot, tool: Tool): Entity {
  const reference = { template: tool.id, owner: ownerRef(tool.owner) };
  // Rule 1.
  const image = tool.template?.image;
  const label = named(snapshot, image?.digest, brief(tool.id));
  // Rule 2.
  const subject: Subject = { type: "tool", ...reference };
  const detail = `${label} — ${tool.id} · ${whose(tool.owner)}`;
  if (away(tool.owner)) return { key: toolKey(tool), kind: "tool", label, detail, owner: tool.owner, subject };
  // Rule 3.
  const frontend = image !== undefined && snapshot.frontends.has(image.digest) ? { tool: reference } : undefined;
  return { key: toolKey(tool), kind: "tool", label, detail, owner: tool.owner, subject, files: { tool: reference }, frontend };
}

/** Where the daemon stands with a provider, in a word or two. */
const STANDING: Record<Provider["status"]["type"], string> = { disconnected: "disconnected", connected: "connected", different_version: "a different version" };

/**
 * The entity a provider is — the record the daemon keeps of one: named
 * by its description, else by its subject; its line its direction —
 * outgoing to its address, or incoming — and where the daemon stands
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
        volumes: provider.endpoints.info.server.response.volumes(said),
        images: said.images?.store !== undefined,
        containers: said.containers !== undefined,
        fuse: said.volumes_ephemeral?.fuse_serve === true,
      }
    : { volumes: true, images: true, containers: true, fuse: true };
  const capacity: Capacity = { connected: p.status.type === "connected", amounts: p.capacity, offers };
  return { key: providerKey(p), kind: "provider", label: p.description || subject, detail: `${issuer} ${subject} — ${line}`, line, capacity };
}

/**
 * The entity a daemon is — the record the daemon keeps of one
 * account of ours on another daemon: named by its description, else by
 * the remote's subject; its line our account there and whether the
 * daemon is connected to it; its record's ID, which a route to it
 * takes. It has no log, no files and no container here.
 */
function daemonEntity(d: Daemon): Entity {
  const { issuer, subject } = d.daemon;
  const line = `as ${d.identity.subject} · ${d.connected ? "connected" : "disconnected"}`;
  return { key: daemonKey(d), kind: "daemon", label: d.description || subject, detail: `${issuer} ${subject} — ${line}`, line, daemon: { id: d.id } };
}

/**
 * The model a snapshot makes.
 *
 * The rules:
 *
 * 1. Every listed account, agent and tool is an entity, linked or not,
 *    with its live state (`Live`). A tool is named by its image's name
 *    (`imageNames`) where the image said one (`toolEntity`); each
 *    carries whose log it is (`Subject`), and an agent or a tool of
 *    this daemon whose files (`Files`). Another daemon's tool has no
 *    files here.
 * 2. An event's party that no list holds is an entity too, made from
 *    the event, and carries no subject: its log is not asked for.
 * 3. Every event joins its sender to its receiver, that way. An event
 *    whose sender is its receiver joins nothing.
 * 4. All the events between two entities, either way, are one pair,
 *    which says which ways they ran.
 * 5. Every listed volume is an entity, with no subject — it has no log —
 *    but its files,
 *    and every agent that names it in its mounts joins it by a mount: a
 *    pair of its own, never merged with the events between the two.
 * 6. Every listed provider is an entity, with its live state —
 *    connected — and no subject, files or container (`providerEntity`).
 * 7. Every listed daemon is an entity, with its live state —
 *    connected — its record's ID, and no subject, files or container
 *    (`daemonEntity`).
 */
export function model(snapshot: Snapshot): Model {
  const entities = new Map<string, Entity>();
  const put = (e: Entity) => {
    if (!entities.has(e.key)) entities.set(e.key, e);
  };
  // Rule 1.
  for (const a of snapshot.accounts) {
    const { issuer, subject } = a.identity;
    // An administrator the daemon's configuration names reads its log as the `admin` subject.
    const of: Subject = { type: a.admin ? "admin" : "account", issuer, subject };
    put({ key: accountKey(a), kind: "account", label: subject, detail: `${subject} at ${issuer}${a.admin ? " — admin" : ""}`, subject: of, live: accountLive(a) });
  }
  for (const a of snapshot.agents) {
    const label = a.name ?? short(a.template, a.index);
    const agent = { template: a.template, index: a.index };
    put({ key: agentKey(a), kind: "agent", label, detail: `${label} — ${a.template} #${a.index}`, agent, subject: { type: "agent", ...agent }, files: { agent }, live: activeLive(a) });
  }
  for (const tool of snapshot.tools) put({ ...toolEntity(snapshot, tool), live: activeLive(tool) });
  for (const v of snapshot.volumes) {
    const mib = Math.round(v.bytes / 1048576);
    put({ key: volumeKey(v), kind: "volume", label: v.name, detail: `${v.name} — ${mib} MiB, ${v.mode}`, files: { volume: { provider: v.provider, name: v.name } } });
  }
  // Rule 6.
  for (const p of snapshot.providers) put({ ...providerEntity(p), live: providerLive(p) });
  // Rule 7.
  for (const d of snapshot.daemons) put({ ...daemonEntity(d), live: daemonLive(d) });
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
  // Rule 5: a mount is a pair of its own, never one an event made.
  for (const v of snapshot.volumes) {
    for (const agent of v.agents ?? []) {
      const a = agentKey(agent as Agent);
      const b = volumeKey(v);
      if (!entities.has(a)) continue;
      pairs.set(`m\n${a}\n${b}`, { a, b, ab: false, ba: false, mount: true });
    }
  }
  const images = new Map<string, string>();
  for (const tool of snapshot.tools) {
    const digest = tool.template?.image.digest;
    const name = digest === undefined ? undefined : snapshot.names.get(digest);
    if (name !== undefined) images.set(tool.id, name);
  }
  return { entities: [...entities.values()], pairs: [...pairs.values()], images };
}
