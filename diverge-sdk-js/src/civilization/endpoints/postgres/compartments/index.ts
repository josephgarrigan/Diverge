// The compartments of the database: the three a container reaches,
// listed, tagged and deleted.
//
// A container's driver dials one of three scopes, `instance`,
// `template` or `image`, and each is a `Compartment`: one login role
// and one database of the same name, owned by the role, on the
// civilization's Postgres server. A compartment goes with what it is of:
//
// 1. **An agent's `instance`** goes with the agent's delete.
// 2. **A tool's `instance`** goes with the tool: with its delete, or
//    with the delete of the agent that owns it. A tool no agent has
//    keeps its own. A tool that is nobody's in particular has none.
// 3. **A `template`** goes with its template's delete, an agent
//    template's or a tool template's, by its own request or, a tool
//    template's, with an agent, and by nothing else: a tool
//    template's stays as the tools made from the template come and
//    go.
// 4. **An `image`** goes by `delete` alone: an agent's image's only
//    while no agent template there is contains the image; a tool's
//    image's only while no tool template there is contains the image.
//
// Each item's `deletable` says whether a delete would be allowed now:
// `false` for the compartments of rules 1 to 3, always. A delete of a
// compartment a container holds a connection through is `InUse`.

export * from "./compartment.js";
export * as list from "./list/index.js";
export * as get from "./get/index.js";
export * as tag from "./tag/index.js";
export * as untag from "./untag/index.js";
export * as delete from "./delete/index.js";
export * as create from "./create/index.js";
export * as connect from "./connect/index.js";
