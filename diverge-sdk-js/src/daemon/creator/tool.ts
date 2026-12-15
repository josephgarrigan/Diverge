// A tool as a creator.

import { z } from "zod";
import { Owner } from "../key/owner.js";

/** As this type writes it. */
const Now = z.object({
  /** The template. */
  template: z.string(),
  /** The owner. */
  owner: Owner,
});

/** Rule 1: a 1.0.3 dependency tool, as a creator named one. */
const Dependency = z.object({
  /** The 1.0.3 dependency tool. */
  dependency: z.object({
    /** The template. */
    template: z.string(),
    /** The owner. */
    owner: Owner,
  }),
});

/** Rule 2: a 1.0.3 tool on record, as a creator named one: its `index` and its `name` are members this reads past. */
const Record = z.object({
  /** The 1.0.3 tool on record. */
  record: z.object({
    /** The template. */
    template: z.string(),
  }),
});

/**
 * A tool of the client's that made something, named once and for all
 * by the template it was made from and whose it is: see `key.Tool`.
 * Another daemon's tool makes nothing here, so the owner is never
 * one. Its members sit beside the creator's own `type`:
 * `{"type":"tool","template":…,"owner":…}`.
 *
 * # What a 1.0.3 daemon wrote
 *
 * A creator is kept wherever a thing's maker or a message's sender
 * is: on records, and in every agent's log, which is read strictly
 * and for good. A 1.0.3 daemon wrote a tool there in two shapes this
 * one writes neither of, and both are read. The rules:
 *
 * 1. **`{"dependency":{"template":…,"owner":…}}`** is the tool of
 *    that template and that owner: the same two members, one level
 *    down.
 * 2. **`{"record":{"template":…,"index":…,"name":…}}`** was a tool
 *    made by a request of its own, which had no owner. It is read as
 *    the tool of that template that is nobody's in particular, its
 *    index and its name let go: a tool that is no longer there, which
 *    a creator may always name.
 * 3. **Read, never written.** Either is written again as this type
 *    writes it, by whatever writes the record or sends the item on.
 *
 * The schema is every shape a tool creator is read from — this
 * daemon's, and the two of 1.0.3, tried in that order as serde tries
 * them — and a parse gives the one it is written in, so the inferred
 * type is that one alone: `template`, the tool template the tool was
 * made from, by id, and `owner`, whose the tool is, a `key.Owner`.
 */
export const Tool = z.union([
  Now,
  Dependency.transform(({ dependency }): z.infer<typeof Now> => ({ template: dependency.template, owner: dependency.owner })),
  Record.transform(({ record }): z.infer<typeof Now> => ({ template: record.template, owner: "template" })),
]);
export type Tool = z.infer<typeof Tool>;
