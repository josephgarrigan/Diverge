// How far a dependency tool is shared.

import { z } from "zod";

/**
 * What a dependency tool is one of: one per parent agent, or one for
 * every agent that declares it, whatever template they are made
 * from. A tool's document states one, read where the image is
 * declared as a dependency and not where it is made into a standalone
 * tool; an agent's has none. The scope names the tool — the
 * same declaration under the same scope key is the same tool, joined
 * and not made again. It does not name what the tool's compartments
 * are — those are of the same three scopes for every container, see
 * `container_proxy.inside.Scope` — but for one thing: a
 * template-scoped tool runs for no one agent, and so has no `instance`
 * compartment.
 * Snake case on the wire: `"instance"`, `"template"`.
 */
export const Scope = z.enum(["instance", "template"]);
export type Scope = z.infer<typeof Scope>;
