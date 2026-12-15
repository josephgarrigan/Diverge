// Grants: what a role allows, kind by kind.
//
// A GRANT is one permission over one kind of thing the daemon holds —
// agents, agent templates, tools, tool templates, providers, daemons,
// accounts, roles, volumes, the database, its compartments, the
// events, images, the host's identities — and a role is a list of
// them, held by accounts. On the wire a grant is one object with one
// member, named for the kind, whose value is the kind's permission:
// `{"agents":…}`, `{"providers":…}`. Every kind's permission takes
// one of these shapes, and the shape is the logic:
//
// - **To make.** A bare array of the kind's making actions — the ones
//   that bring something into being: a create, an add, a login —
//   `{"agents":["create"]}`. Holding the action is the whole of it;
//   nothing is judged but that it is held, since there is nothing yet
//   to judge it over.
// - **Over what exists.** An object of `actions`, the kind's actions
//   over what exists, and `within`, how far they reach:
//   `{"agents":{"actions":["get","message"],"within":{"all_tags":["crew"]}}}`.
//   `within` is the string `"any"`, every one of the kind the daemon
//   holds, or the kind's own list filter — the one its `list` request
//   takes, `agents.list`'s `Filter` for agents, and so on — read as a
//   TEST: a thing passes when it passes every member the filter
//   gives, and a filter with no member passes everything. A `within`
//   reaches all, exactly the records it names, or by tags, and never
//   two of them: a filter that names records and tags together, or
//   names records by two members, does not decode — see `only`. Its
//   other members narrow whichever it is. "These records, or anything
//   tagged so" is two grants: grants only add, and none takes from
//   another.
// - **Tagging.** For the kinds that carry tags, an object of
//   `actions`, `tag` or `untag` or both, `within` as above, and
//   `tags`, which tags may be put on or taken off: `"any"`, or the
//   list of them.
//   `{"agents":{"actions":["tag"],"within":"any","tags":["crew","idle"]}}`.
// - **Giving agents tools.** For tool templates alone, an object of
//   `actions`, `attach` or `detach` or both, `within`, the templates
//   they reach, and `agents`, the agents they reach:
//   `{"tools_templates":{"actions":["attach"],"within":"any","agents":{"all_tags":["crew"]}}}`.
//   A change to the tools an agent's record lists is judged by it,
//   and one grant must reach both the template and the agent: see
//   `tools_templates.Permission`.
// - **Over the one thing.** For the database, of which the daemon
//   serves exactly one, and the events, one graph of which it keeps,
//   a bare array of the kind's actions,
//   `{"postgres":["get","list"]}`, `{"events":["list"]}`:
//   there is nothing to name and nothing to narrow, so holding the
//   action is the whole of it, as for making.
//
// Each shape is its own variant with its own members, and an object
// that is none of them does not decode: an action of one shape among
// another's — `tag` among the actions over what exists, `get` among
// the tagging ones — is malformed, not refused.
//
// # How a request is judged
//
// Every request is an action of one kind and, when it acts on what
// exists, names the things it acts on. The daemon collects every grant
// of that action from every role the account holds, and the request is
// allowed when any one of them allows it: holds the making action, or
// reaches every thing the request names. No grant denies, so the union
// is the whole rule, and the order of roles and of grants never
// matters. An action no grant allows is refused, and the refusal is
// the endpoint's `Forbidden`. A list is judged thing by thing: it
// sends what the account's `list` grants over the kind reach and
// nothing else, narrowed further by the request's own filter, and is
// `Forbidden` only when no grant allows `list` over the kind at all. A
// container created under no account holds no grant.
//
// One action names no endpoint of its own kind: `grant` over roles,
// naming the role in an account's `roles` at the account's create or
// edit. A request that names several things — an account and its
// roles, a tool template and an agent — is allowed when every one of
// them is.
//
// Moving files is two-sided. A download takes `download` over its
// source; an upload takes `upload` over the agent, the tool or the
// volume it lands in; a transfer takes `transfer` over its source and
// `upload` over the agent, the tool or the volume it lands in. A grant
// reaches a container or a volume whole: which paths within it may be
// read or written is not a grant's to narrow. A tool is reached as its
// own record, by the tools list filter, whichever agent has it and
// however it came to be.
//
// Mounting is two-sided the same way: naming a volume in a container's
// mounts — a volume mount of the provider it is pinned to, or a FUSE
// mount of a file or a directory in it — at an agent's create or
// edit, or at an agent template's or a tool template's create, takes
// `mount` over the volume, beside the `create` or `edit` grant the
// request takes.
//
// # The actions are the shared ones
//
// Every kind's `Make` and `Over`, with `Tagging` and `Within`, are
// defined once in `shared.permission` and re-exported here: the grants
// a container's program declares are made of the same actions,
// reaching all, the records listed or by tags, and a grant here
// reaches by the kind's own filter. The kinds that carry tags —
// agents, agent templates, tools, tool templates, providers, remote
// daemons, accounts, roles, volumes, the database's compartments and
// the host's identities — have the tagging shape, and all of them but
// tools and compartments the making shape: a tool comes to be by an
// agent's having it, and a compartment's `create` reaches as its other
// actions do. The database and the events carry none, and their grants
// are bare lists of actions. A grant a container's program declares
// becomes one of these by `convert`: the same actions, reaching by a
// filter that names the records it listed, or one of its tags alone,
// which is how a container's requests are judged.
//
// The providers' grants are the exception: the providers list filter
// names no tags, so a grant over providers, or through them — the
// daemons connected to them, in `providers_daemons`, and the daemon's
// Stores on them, in `images` — reaches by a test of its own,
// `providers.Reach`: the providers named by identity, those whose
// records carry some tags, or both.

export * from "./grant.js";
export * from "./convert.js";
export { Tagging, within } from "../../shared/permission/index.js";
export type { Within } from "../../shared/permission/index.js";

export * as agents from "./agents/index.js";
export * as agents_templates from "./agents_templates/index.js";
export * as tools from "./tools/index.js";
export * as tools_templates from "./tools_templates/index.js";
export * as providers from "./providers/index.js";
export * as providers_daemons from "./providers_daemons/index.js";
export * as daemons from "./daemons/index.js";
export * as accounts from "./accounts/index.js";
export * as roles from "./roles/index.js";
export * as volumes from "./volumes/index.js";
export * as postgres from "../../shared/permission/postgres/index.js";
export * as postgres_compartments from "./postgres_compartments/index.js";
export * as events from "../../shared/permission/events/index.js";
export * as images from "./images/index.js";
export * as identities from "./identities/index.js";
