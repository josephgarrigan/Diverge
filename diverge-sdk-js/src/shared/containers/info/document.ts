// The image's document, as the wire carries it parsed.

import { z } from "zod";

import { serdeJson, skipFalse } from "../../../wire/encode.js";
import { Description } from "../../description.js";
import { Chat } from "./chat.js";
import { falseOr } from "./false_or.js";
import { Mode } from "./mode.js";
import { Name, named } from "./name.js";
import { ParseError } from "./parse_error.js";
import { Scope } from "./scope.js";
import { StructuredDecisions } from "./structured_decisions.js";

/**
 * What every document has, whichever of the two it is: the image's
 * own name, what it is in one line, the JSON Schema of its arguments,
 * and the memory and the disk a container of it needs, in bytes.
 */
const common = {
  name: Name,
  description: Description,
  schema: z.json(),
  memory: z.number().int().nonnegative(),
  disk: z.number().int().nonnegative(),
};

/** The prose beneath the frontmatter: every document's last member, as the Rust declares it. */
const body = z.string();

/**
 * What a tool's document has, and no agent's: the doors of its
 * program. `frontend`: whether it serves pages beneath
 * `/frontend`. `api`: whether it serves an API beneath `/api`.
 * `authorizer`: whether it answers, on `POST /authorizer`, whether a
 * request may be served. Each
 * `true` only where the frontmatter says so; absent, `false`.
 */
const doors = {
  frontend: skipFalse(z.boolean()),
  api: skipFalse(z.boolean()),
  authorizer: skipFalse(z.boolean()),
};

/**
 * An agent's image's document: `"type":"agent"`. What every document
 * has, how the program chats and makes structured decisions, at least
 * one of the two an object, and how a container of it is kept running:
 * its `mode`, required. It has no `scope`, and no door: an
 * agent's program serves no frontend and no API and is no authorizer,
 * and a document that states `scope`, `frontend`, `api` or
 * `authorizer` is no agent's.
 *
 * `mode`: `lazy`, run while something holds it, or `eager`, kept
 * running for as long as the agent is. See `Mode`.
 */
export const Agent = z
  .strictObject({
    type: z.literal("agent"),
    ...common,
    chat: skipFalse(falseOr(Chat)),
    structured_decisions: skipFalse(falseOr(StructuredDecisions)),
    mode: Mode,
    body,
  })
  .refine((agent) => typeof agent.chat === "object" || typeof agent.structured_decisions === "object");
export type Agent = z.infer<typeof Agent>;

/**
 * A tool's image's document: `"type":"tool"`. What every document
 * has, its two doors, the `mode` its tools are kept by and the
 * `scope` a tool of it is shared by, both required. A tool is made
 * from the image by a tool template of it — see
 * `civilization.endpoints.tools` — and an agent comes to have one in one
 * of two ways, which the image does not choose between: by its template,
 * which lists the tool template, for as long as the agent is; or
 * attached, by a caller who may detach it. The image's `mode` and its
 * `scope` are read either way:
 * how the tool is kept running, and how far it is shared.
 */
export const Tool = z.strictObject({
  type: z.literal("tool"),
  ...common,
  mode: Mode,
  scope: Scope,
  ...doors,
  body,
});
export type Tool = z.infer<typeof Tool>;

/**
 * `/.diverge/DIVERGE.md`, parsed: an agent's image's document or a
 * tool's, told apart by `type`. Both have `name`, `description`,
 * `schema`, `memory`, `disk` and `mode`. An agent's has `chat` and
 * `structured_decisions` besides, at least one of them an object. A
 * tool's has `scope` besides, and `frontend` where its program serves
 * one, `api` where its program serves one, and `authorizer` where
 * its program is one; an agent's has none of the four. An image is one of the two and never both.
 *
 * `document.mode` is how an agent or a tool made from the image is
 * kept running, whichever type it is: the Rust's `Document::mode`.
 */
export const Document = z.union([Agent, Tool]);
export type Document = z.infer<typeof Document>;

/**
 * A document's frontmatter members less its `type`, in the Rust's
 * order and as serde writes them: the name, the description, the
 * schema, the memory, the disk; in an agent's `chat` and
 * `structured_decisions`, each left out when `false`, then `mode`; in
 * a tool's `mode` and `scope`, then `frontend`, `api` and `authorizer`, each left
 * out unless `true`. The body is not among them.
 */
export function members(document: Document): Record<string, unknown> {
  const { name, description, schema, memory, disk } = document;
  if (document.type === "agent") {
    return {
      name,
      description,
      schema,
      memory,
      disk,
      ...(document.chat === undefined || document.chat === false ? {} : { chat: document.chat }),
      ...(document.structured_decisions === undefined || document.structured_decisions === false ? {} : { structured_decisions: document.structured_decisions }),
      mode: document.mode,
    };
  }
  return {
    name,
    description,
    schema,
    memory,
    disk,
    mode: document.mode,
    scope: document.scope,
    ...(document.frontend === true ? { frontend: true } : {}),
    ...(document.api === true ? { api: true } : {}),
    ...(document.authorizer === true ? { authorizer: true } : {}),
  };
}

/**
 * An agent's frontmatter as written, less its `type`: these members
 * and no other. `mode` is required: absent is refused as any missing
 * member is, by this schema's own error.
 */
const AgentFrontmatter = z.strictObject({
  name: z.string(),
  description: Description,
  schema: z.json(),
  memory: z.number().int().nonnegative(),
  disk: z.number().int().nonnegative(),
  chat: skipFalse(falseOr(Chat)),
  structured_decisions: skipFalse(falseOr(StructuredDecisions)),
  mode: Mode,
});

/**
 * An agent's frontmatter as a backwards-compatible parse reads it:
 * `AgentFrontmatter` but that `mode` may be absent, which `parse`
 * reads as `lazy`.
 */
const CompatibleAgentFrontmatter = AgentFrontmatter.extend({ mode: Mode.optional() });

/** A tool's frontmatter as written, less its `type`: these members and no other. */
const ToolFrontmatter = z.strictObject({
  name: z.string(),
  description: Description,
  schema: z.json(),
  memory: z.number().int().nonnegative(),
  disk: z.number().int().nonnegative(),
  mode: Mode,
  scope: Scope,
  frontend: skipFalse(z.boolean()),
  api: skipFalse(z.boolean()),
  authorizer: skipFalse(z.boolean()),
});

/** Whether one line, with or without the `\n` that ends it, is a fence: exactly `---`. */
function isFence(line: string): boolean {
  return (line.endsWith("\n") ? line.slice(0, -1) : line) === "---";
}

/** Rules 6 and 7 of `parse`: `name` is an image's name, and `schema` is an object. */
function held(name: string, schema: unknown): void {
  if (!named(name)) {
    throw new ParseError("name");
  }
  if (typeof schema !== "object" || schema === null || Array.isArray(schema)) {
    throw new ParseError("not_object");
  }
}

/**
 * Read a `/.diverge/DIVERGE.md` from its text, as the Rust's
 * `Document::parse` does.
 *
 * `backwardsCompatible` reads a document by the rules as they were
 * when it may have been written, rather than as they are: it is for a
 * party that holds documents written before a rule was made stricter —
 * a registry, serving the images it already holds — and is `false` for
 * every party that takes a document in now. Every rule a release makes
 * stricter is relaxed by it, and only by it, as rule 5 states of an
 * agent's `mode`.
 *
 * The rules, in the order they are checked:
 *
 * 1. The text begins with a line that is exactly `---`; a line ends at
 *    `\n`, so a fence followed by a space or a carriage return is not
 *    one. Otherwise `no_frontmatter`.
 * 2. The frontmatter is every line after it up to the next line that
 *    is exactly `---`, which closes it. No such line is `unterminated`.
 * 3. The frontmatter parses as JSON into one object. Otherwise `json`.
 * 4. The object's `type` is the string `agent` or the string `tool`.
 *    Otherwise `type`.
 * 5. The object's other members are exactly its type's: both have
 *    `name`, `description` (a `Description`), `schema`, `memory`,
 *    `disk` and `mode` (the string `lazy` or the string `eager`), all
 *    six required — but that, read `backwardsCompatible`, an agent's
 *    `mode` absent is `lazy`, as every agent was before an agent's
 *    document stated one; an agent's perhaps `chat` and
 *    `structured_decisions`, each `false` or an object; a tool's
 *    `scope`, required, and perhaps `frontend`, `api` and `authorizer`,
 *    each a boolean. A member missing — an agent's `mode` among them, unless
 *    the parse is backwards compatible — one that is none of its
 *    type's (`chat` or `structured_decisions` in a tool's, `scope`,
 *    `frontend`, `api` or `authorizer` in an agent's), or one of the wrong type is
 *    `json`.
 * 6. `name` is an image's name, as `named` states one. Otherwise
 *    `name`.
 * 7. `schema` is an object. Otherwise `not_object`.
 * 8. In an agent's, at least one of `chat` and `structured_decisions`
 *    is an object. Otherwise `neither`.
 * 9. The body is everything after the closing line, as the author left
 *    it: nothing is trimmed.
 *
 * The document comes out as the wire carries it: `type` first, the
 * members in the Rust's order, a `false` one left out, the body last.
 * The text's size is not among the rules: whoever reads the file holds
 * it to `MAX_BYTES` first.
 */
export function parse(text: string, backwardsCompatible: boolean): Document {
  // Rule 1.
  let newline = text.indexOf("\n");
  let end = newline === -1 ? text.length : newline + 1;
  if (text.length === 0 || !isFence(text.slice(0, end))) {
    throw new ParseError("no_frontmatter");
  }
  // Rule 2.
  const start = end;
  for (;;) {
    if (end >= text.length) {
      throw new ParseError("unterminated");
    }
    newline = text.indexOf("\n", end);
    const next = newline === -1 ? text.length : newline + 1;
    if (isFence(text.slice(end, next))) {
      return of(text.slice(start, end), text.slice(next), backwardsCompatible);
    }
    end = next;
  }
}

/** Rules 3 to 8 of `parse`, over the frontmatter's text, with the body it closes over. */
function of(frontmatter: string, body: string, backwardsCompatible: boolean): Document {
  // Rule 3.
  let value: unknown;
  try {
    value = JSON.parse(frontmatter);
  } catch (cause) {
    throw new ParseError("json", cause);
  }
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new ParseError("json");
  }
  // Rule 4.
  const { type, ...rest } = value as Record<string, unknown>;
  if (type === "agent") {
    // Rules 5 to 8.
    const parsed = (backwardsCompatible ? CompatibleAgentFrontmatter : AgentFrontmatter).safeParse(rest);
    if (!parsed.success) {
      throw new ParseError("json", parsed.error);
    }
    const agent = { ...parsed.data, mode: parsed.data.mode ?? "lazy" };
    held(agent.name, agent.schema);
    if (typeof agent.chat !== "object" && typeof agent.structured_decisions !== "object") {
      throw new ParseError("neither");
    }
    const document = { type: "agent" as const, ...agent, body };
    return { type: "agent", ...(members(document) as Omit<Agent, "type" | "body">), body };
  }
  if (type === "tool") {
    const parsed = ToolFrontmatter.safeParse(rest);
    if (!parsed.success) {
      throw new ParseError("json", parsed.error);
    }
    const tool = parsed.data;
    held(tool.name, tool.schema);
    const document = { type: "tool" as const, ...tool, body };
    return { type: "tool", ...(members(document) as Omit<Tool, "type" | "body">), body };
  }
  throw new ParseError("type");
}

/**
 * Write the document back as its text, as the Rust's
 * `Document::render` does: `---`, the frontmatter — `type` first, then
 * the members `members` gives, in that order, an agent's `mode` among
 * them — pretty-printed as
 * `serde_json` prints it, `---`, and the body, each fence on a line of
 * its own. `parse` of what it writes is this document again, member
 * for member: a pretty-printed object has no line that is exactly
 * `---`, and the body is copied verbatim.
 */
export function render(document: Document): string {
  const frontmatter = serdeJson({ type: document.type, ...members(document) }, true);
  return `---\n${frontmatter}\n---\n${document.body}`;
}
