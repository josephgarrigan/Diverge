// One tool, as a grant lists it.

import { z } from "zod";
import { Key as Agent } from "../agents/key.js";

/**
 * Whose a listed tool is: the one agent it is for, or nobody in
 * particular. Externally tagged on the wire, snake case:
 * `{"agent":{"template":…,"index":…}}`, or the string `"template"`. An
 * agent is named by its template and index and never by its name,
 * which may be given again. A tool another civilization runs has no form
 * here: no list names one.
 */
export const Owner = z.union([
  /** The one agent, once and for all: a tool's whose template's image's `scope` is `instance`. */
  z.strictObject({ agent: Agent }),
  /** Nobody in particular: a tool's whose template's image's `scope` is `template`. */
  z.literal("template"),
]);

export type Owner = z.infer<typeof Owner>;

/**
 * One tool a grant reaches, by what names it once and for all on the
 * civilization that holds it: the tool template it is made from, and whose
 * it is. One JSON object, `{"template":…,"owner":…}`. No other member
 * decodes.
 */
export const Key = z.strictObject({
  /** The tool template, by id. */
  template: z.string(),
  /** Whose the tool is: see `Owner`. */
  owner: Owner,
});

export type Key = z.infer<typeof Key>;
