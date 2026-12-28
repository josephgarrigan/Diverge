// A container's declared grants, as grants of the civilization's.

import * as permission from "../../shared/permission/index.js";
import type { Tagging, Tags, Within } from "../../shared/permission/index.js";
import type { Filter as AccountsFilter } from "../endpoints/accounts/list/client/request/filter.js";
import type { Filter as AgentsFilter } from "../endpoints/agents/list/client/request/filter.js";
import type { Filter as AgentsTemplatesFilter } from "../endpoints/agents/templates/list/client/request/filter.js";
import type { Filter as CivilizationsFilter } from "../endpoints/civilizations/list/client/request/filter.js";
import type { Filter as IdentitiesFilter } from "../endpoints/identities/list/client/request/filter.js";
import type { Filter as PostgresCompartmentsFilter } from "../endpoints/postgres/compartments/list/client/request/filter.js";
import type { Filter as RolesFilter } from "../endpoints/roles/list/client/request/filter.js";
import type { Filter as ToolsFilter } from "../endpoints/tools/list/client/request/filter.js";
import type { Filter as ToolsTemplatesFilter } from "../endpoints/tools/templates/list/client/request/filter.js";
import type { Grant } from "./grant.js";
import type * as accounts from "./accounts/index.js";
import type * as agents from "./agents/index.js";
import type * as agents_templates from "./agents_templates/index.js";
import type * as civilizations from "./civilizations/index.js";
import type * as identities from "./identities/index.js";
import type * as postgres_compartments from "./postgres_compartments/index.js";
import type * as providers from "./providers/index.js";
import type * as roles from "./roles/index.js";
import type * as tools from "./tools/index.js";
import type * as tools_templates from "./tools_templates/index.js";
import type { Reach as ProvidersReach } from "./providers/reach.js";

/**
 * One tagging grant held within a reach no civilization grant can say: the
 * tagging actions, and the tags they may touch. Whether a record is
 * within the reach is the civilization's to read; whether a tag may be
 * touched is `covers`.
 */
export interface Tagged {
  /** `tag`, `untag`, or both. */
  actions: Tagging[];
  /** Which tags: `"any"`, or only these. */
  tags: Within<string[]>;
}

/** Whether `tagged` holds `action` and may touch every one of `tags`. */
export function covers(tagged: Tagged, action: Tagging, tags: readonly string[]): boolean {
  return tagged.actions.includes(action) && (tagged.tags === "any" || tags.every((tag) => (tagged.tags as string[]).includes(tag)));
}

/**
 * The actions a container's declaration holds within `self`, one list
 * for each kind a container can be. The rules:
 *
 * 1. **The container's own record.** The word reaches the one record
 *    the container is of: an agent's container its agent, a tool's
 *    its tool.
 * 2. **Nothing of another kind.** An agent that declares `self` over
 *    tools, and a tool that declares it over agents, holds actions
 *    that reach nothing: the lists are kept as declared, and which
 *    record the container is of is the civilization's to know.
 * 3. **Tagging the same way**, kept with the tags it may touch: see
 *    `Tagged`.
 */
export interface Own {
  /** Over agents. */
  agents: permission.agents.Over[];
  /** Over tools. */
  tools: permission.tools.Over[];
  /** Tagging agents. */
  agents_tagging: Tagged[];
  /** Tagging tools. */
  tools_tagging: Tagged[];
}

/**
 * The actions a container's declaration holds within `attached`, one
 * list for each kind the word is of. The rules:
 *
 * 1. **The other side.** The word reaches the records on the other
 *    side from the container that holds the grant: for a tool, the
 *    agents that have it, declared or listed; for an agent, the tools
 *    it has, either way.
 * 2. **Nothing on its own side.** A tool that declares `attached`
 *    over tools, and an agent that declares it over agents, holds
 *    actions that reach nothing: the lists are kept as declared, and
 *    who has what is the civilization's to read.
 * 3. **Tagging the same way.** A tagging grant within `attached`
 *    reaches what an ordinary one does, and is kept with the tags it
 *    may touch: see `Tagged`.
 * 4. **The templates of the other side.** Over agent templates, the
 *    word reaches the template of every agent that has the tool; over
 *    tool templates, the template of every tool of this civilization the
 *    agent has. On its own side it reaches nothing, as rule 2 states.
 */
export interface Attached {
  /** Over agents. */
  agents: permission.agents.Over[];
  /** Over agent templates. */
  agents_templates: permission.agents_templates.Over[];
  /** Over tool templates. */
  tools_templates: permission.tools_templates.Over[];
  /** Over tools. */
  tools: permission.tools.Over[];
  /** Tagging agents. */
  agents_tagging: Tagged[];
  /** Tagging agent templates. */
  agents_templates_tagging: Tagged[];
  /** Tagging tool templates. */
  tools_templates_tagging: Tagged[];
  /** Tagging tools. */
  tools_tagging: Tagged[];
}

/**
 * The tool templates an `Attaching` reaches: `"attached"`, the
 * template of every tool the container has, where it is an agent's,
 * and none where it is a tool's; or what a civilization grant says, every
 * one, or the filter's.
 */
export type AttachingTemplates = "attached" | { readonly within: Within<ToolsTemplatesFilter> };

/**
 * The agents an `Attaching` reaches: `"attached"`, the agents that
 * have the tool, where the container is a tool's, and none where it
 * is an agent's; `"self"`, the agent the container is of, and none
 * where it is a tool's; or what a civilization grant says, every one, or
 * the filter's.
 */
export type AttachingAgents = "attached" | "self" | { readonly within: Within<AgentsFilter> };

/**
 * One attach grant a container's declaration holds, one of whose two
 * reaches is a word no grant of the civilization's own can say: the
 * actions, the tool templates they reach, and the agents they reach.
 * An attach grant both of whose reaches a civilization grant can say is one
 * of the `Converted.grants`, and is not kept here. The rule is a
 * civilization attach grant's: it allows giving an agent a tool, or taking
 * one, only where it reaches both the template and the agent.
 */
export interface Attaching {
  /** `attach`, `detach`, or both. */
  actions: permission.tools_templates.Attach[];
  /** The tool templates it reaches. */
  templates: AttachingTemplates;
  /** The agents it reaches. */
  agents: AttachingAgents;
}

/**
 * A container's grants — a tool's or an agent's — as its program
 * declared them at registration and as the civilization judges them: the
 * civilization's grants, each the same actions reaching as the declared
 * reach says — every one, the kind's own filter naming exactly the
 * records listed, or the filter carrying the tags alone — and, apart
 * from them, since no grant of the civilization's own can say it, the
 * actions held within `attached`, kind by kind, ordinary and tagging,
 * which the civilization judges by what has the container, or what it has:
 * see `Attached`; and the actions held within `self`, which it judges by
 * which record the container is of: see `Own`. `never_active` is a
 * civilization grant of its own, its filter `{"active": "never"}`. Nothing
 * is widened: a filter naming records reaches those records and
 * nothing else, a filter of tags alone what the tags test reaches and
 * nothing else, `attached` the agents that have the tool, or the
 * tools the agent has, and nothing else, and `never_active` the agents
 * that have never run and nothing else.
 */
export interface Converted {
  /** The grants a role could hold, judged as a role's are. */
  grants: Grant[];
  /** The actions held within `attached`, kind by kind. */
  attached: Attached;
  /** The actions held within `self`, kind by kind. */
  own: Own;
  /** The attach grants one of whose reaches is a word no grant of the civilization's own can say: see `Attaching`. */
  attaching: Attaching[];
}

/** A container's declared grants, converted: the Rust's `From<Vec<permission::Grant>> for Converted`. */
export function convert(grants: readonly permission.Grant[]): Converted {
  const converted: Converted = {
    grants: [],
    attached: {
      agents: [],
      agents_templates: [],
      tools_templates: [],
      tools: [],
      agents_tagging: [],
      agents_templates_tagging: [],
      tools_templates_tagging: [],
      tools_tagging: [],
    },
    own: {
      agents: [],
      tools: [],
      agents_tagging: [],
      tools_tagging: [],
    },
    attaching: [],
  };
  for (const grant of grants) {
    const civilization = civilizationGrant(grant, converted.attached, converted.own, converted.attaching);
    if (civilization !== null) {
      converted.grants.push(civilization);
    }
  }
  return converted;
}

/** Where a declared `within` lands: a civilization `within`, or one of the two words no civilization grant can say. */
type Judged<F> = { readonly within: Within<F> } | "attached" | "self";

/** Where a word's actions go, for a kind that has it; absent, the kind has no such word. */
interface Sinks<O> {
  readonly attached?: { readonly over: O[]; readonly tagging: Tagged[] };
  readonly own?: { readonly over: O[]; readonly tagging: Tagged[] };
}

/**
 * One permission of the three shapes — to make, over, tagging — with
 * its `within` judged: the civilization's permission, or `null` where the
 * actions went to `attached` or `own`.
 */
function shaped<M, O, W, F>(
  declared: readonly M[] | { actions: O[]; within: W } | { actions: Tagging[]; within: W; tags: Within<string[]> },
  judge: (within: W) => Judged<F>,
  sinks: Sinks<O>,
): unknown {
  // Built by construction: the declared shape, its `within` the civilization's.
  if (Array.isArray(declared)) {
    return [...(declared as readonly M[])];
  }
  const object = declared as { actions: O[]; within: W } | { actions: Tagging[]; within: W; tags: Within<string[]> };
  const judged = judge(object.within);
  if ("tags" in object) {
    const { actions, tags } = object;
    if (judged === "attached" || judged === "self") {
      const sink = judged === "attached" ? sinks.attached : sinks.own;
      sink?.tagging.push({ actions, tags });
      return null;
    }
    return { actions, within: judged.within, tags };
  }
  if (judged === "attached" || judged === "self") {
    const sink = judged === "attached" ? sinks.attached : sinks.own;
    sink?.over.push(...object.actions);
    return null;
  }
  return { actions: object.actions, within: judged.within };
}

/**
 * The civilization's grant a shared grant is, or — for a grant within
 * `attached` or within `self`, which no civilization grant can say — `null`,
 * the actions it holds added to `attached` or to `own` to be judged
 * apart, an attach grant one of whose reaches is such a word kept
 * whole in `attaching`.
 */
function civilizationGrant(grant: permission.Grant, attached: Attached, own: Own, attaching: Attaching[]): Grant | null {
  if ("agents" in grant) {
    const p = shaped(grant.agents, agentsJudged, {
      attached: { over: attached.agents, tagging: attached.agents_tagging },
      own: { over: own.agents, tagging: own.agents_tagging },
    });
    return p === null ? null : { agents: p as agents.Permission };
  }
  if ("agents_templates" in grant) {
    const p = shaped(grant.agents_templates, (within: permission.agents_templates.Within) => (within === "attached" ? within : { within: agentsTemplatesWithin(within) }), {
      attached: { over: attached.agents_templates, tagging: attached.agents_templates_tagging },
    });
    return p === null ? null : { agents_templates: p as agents_templates.Permission };
  }
  if ("tools_templates" in grant) {
    const declared = grant.tools_templates;
    if (!Array.isArray(declared) && "agents" in declared) {
      // The attach shape: a civilization grant where both reaches are ones a
      // civilization grant can say, and kept whole in `attaching` otherwise.
      const templates: AttachingTemplates = declared.within === "attached" ? "attached" : { within: toolsTemplatesWithin(declared.within) };
      const reached: AttachingAgents = agentsJudged(declared.agents);
      if (templates !== "attached" && reached !== "attached" && reached !== "self") {
        return { tools_templates: { actions: declared.actions, within: templates.within, agents: reached.within } as tools_templates.Permission };
      }
      attaching.push({ actions: declared.actions, templates, agents: reached });
      return null;
    }
    const p = shaped(
      declared,
      (within: permission.tools_templates.Within) => (within === "attached" ? within : { within: toolsTemplatesWithin(within) }),
      { attached: { over: attached.tools_templates, tagging: attached.tools_templates_tagging } },
    );
    return p === null ? null : { tools_templates: p as tools_templates.Permission };
  }
  if ("tools" in grant) {
    const p = shaped(
      grant.tools,
      (within: permission.tools.Within) => (within === "attached" || within === "self" ? within : { within: toolsWithin(within) }),
      {
        attached: { over: attached.tools, tagging: attached.tools_tagging },
        own: { over: own.tools, tagging: own.tools_tagging },
      },
    );
    return p === null ? null : { tools: p as tools.Permission };
  }
  if ("postgres_compartments" in grant) {
    const p = shaped(grant.postgres_compartments, (within: permission.Reach<permission.postgres_compartments.Listed>) => ({ within: postgresCompartmentsWithin(within) }), {});
    return p === null ? null : { postgres_compartments: p as postgres_compartments.Permission };
  }
  if ("providers" in grant) {
    const p = shaped(grant.providers, (within: permission.Reach<permission.providers.Listed>) => ({ within: providersWithin(within) }), {});
    return p === null ? null : { providers: p as providers.Permission };
  }
  if ("civilizations" in grant) {
    const p = shaped(grant.civilizations, (within: permission.Reach<permission.civilizations.Listed>) => ({ within: civilizationsWithin(within) }), {});
    return p === null ? null : { civilizations: p as civilizations.Permission };
  }
  if ("accounts" in grant) {
    const p = shaped(grant.accounts, (within: permission.Reach<permission.accounts.Listed>) => ({ within: accountsWithin(within) }), {});
    return p === null ? null : { accounts: p as accounts.Permission };
  }
  if ("roles" in grant) {
    const p = shaped(grant.roles, (within: permission.Reach<permission.roles.Listed>) => ({ within: rolesWithin(within) }), {});
    return p === null ? null : { roles: p as roles.Permission };
  }
  if ("postgres" in grant) {
    return { postgres: grant.postgres };
  }
  if ("events" in grant) {
    return { events: grant.events };
  }
  if ("images" in grant) {
    return { images: { actions: grant.images.actions, within: providersWithin(grant.images.within) } };
  }
  const p = shaped(grant.identities, (within: permission.Reach<permission.identities.Listed>) => ({ within: identitiesWithin(within) }), {});
  return p === null ? null : { identities: p as identities.Permission };
}

/** An agents `within` judged: the two words apart, `never_active` the agents that have never run, the rest a filter. */
function agentsJudged(within: permission.agents.Within): Judged<AgentsFilter> {
  if (within === "attached" || within === "self") {
    return within;
  }
  if (within === "never_active") {
    return { within: { active: "never" } };
  }
  if (within === "any") {
    return { within: "any" };
  }
  if ("agents" in within) {
    return { within: { agents: within.agents } };
  }
  return { within: tagged(within) as AgentsFilter };
}

/**
 * A declared reach as the civilization's `within`: `"any"` as it is, a list
 * as the filter `listed` makes of it, and tags as the filter `tags`
 * makes of them. The two filters are never one: a reach is a list or
 * tags and not both, so no filter made here names records and tags
 * together. `member` is the list's one member, which tells a list from
 * a tags test.
 */
function reach<L extends object, F>(within: permission.Reach<L>, member: string, listed: (list: L) => F): Within<F> {
  if (within === "any") {
    return "any";
  }
  return member in within ? listed(within as L) : (tagged(within as Tags) as F);
}

/**
 * A tags test as a filter of tags alone. A member that is empty is left
 * out, as the Rust's `skip_serializing_if = "Vec::is_empty"` leaves it
 * out: `{"all_tags":[]}` and `{}` read alike, and are written as `{}`.
 */
function tagged(test: Tags): Tags {
  return {
    ...(test.all_tags === undefined || test.all_tags.length === 0 ? {} : { all_tags: test.all_tags }),
    ...(test.any_tags === undefined || test.any_tags.length === 0 ? {} : { any_tags: test.any_tags }),
  };
}

function agentsTemplatesWithin(within: permission.Reach<permission.agents_templates.Listed>): Within<AgentsTemplatesFilter> {
  return reach(within, "ids", (listed) => ({ ids: listed.ids }));
}

function toolsTemplatesWithin(within: permission.Reach<permission.tools_templates.Listed>): Within<ToolsTemplatesFilter> {
  return reach(within, "ids", (listed) => ({ ids: listed.ids }));
}

function toolsWithin(within: permission.Reach<permission.tools.Listed>): Within<ToolsFilter> {
  return reach(within, "tools", (listed) => ({ tools: listed.tools }));
}

function accountsWithin(within: permission.Reach<permission.accounts.Listed>): Within<AccountsFilter> {
  return reach(within, "identities", (listed) => ({ identities: listed.identities }));
}

function rolesWithin(within: permission.Reach<permission.roles.Listed>): Within<RolesFilter> {
  return reach(within, "names", (listed) => ({ names: listed.names }));
}

function civilizationsWithin(within: permission.Reach<permission.civilizations.Listed>): Within<CivilizationsFilter> {
  return reach(within, "ids", (listed) => ({ ids: listed.ids }));
}

function identitiesWithin(within: permission.Reach<permission.identities.Listed>): Within<IdentitiesFilter> {
  return reach(within, "identities", (listed) => ({ identities: listed.identities }));
}

function postgresCompartmentsWithin(within: permission.Reach<permission.postgres_compartments.Listed>): Within<PostgresCompartmentsFilter> {
  return reach(within, "compartments", (listed) => ({ compartments: listed.compartments }));
}

/** A reach over providers, or over their Stores: the identities listed, or the tags. */
function providersWithin(within: permission.Reach<permission.providers.Listed>): Within<ProvidersReach> {
  return reach(within, "identities", (listed) => ({ identities: listed.identities }));
}
