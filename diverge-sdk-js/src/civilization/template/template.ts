// What an agent is made from, less its name.

import { z } from "zod";
import { sha256 } from "../../shared/canonical/index.js";
import { Authorizer } from "../authorizer/authorizer.js";
import { Image, hashed as hashedImage } from "../endpoints/agents/create/client/request/image.js";
import { skipEmpty } from "../../wire/encode.js";

/** The members every template has, beside its `type`. */
export const members = {
  /** The image: a digest and its references; the id hashes it with the references absent. */
  image: Image,
  /** How much memory the container has beyond what its image says it needs, in BYTES. The limit, a ceiling and not a hint, is the image's own `memory` and this, summed. */
  extra_memory: z.number().int().nonnegative(),
  /** How much the container may WRITE beyond what its image says it needs, in BYTES. The limit, on its own filesystem only, is the image's own `disk` and this, summed. */
  extra_disk: z.number().int().nonnegative(),
  /** What the image is told once, as the image defines it: any JSON, handed to the container and not read here. */
  arguments: z.json(),
  /** What authorizes every request a container of this template puts to the civilization: see `authorizer`. Required, and part of the id: it never changes. */
  authorizer: Authorizer,
  /**
   * The tools every agent of this template has, by the ids of their
   * tool templates, in the order the agent is served them. Part of the
   * id, the order included. The rules:
   *
   * 1. **Each is a tool template the civilization has**, or the
   *    template is not made: the create answers
   *    `tool_template_not_found`. One listed twice is the create's
   *    error. Nothing else is asked of them here.
   * 2. **An agent has them from its create**, which finds or makes
   *    each, and is refused where one may not be made.
   * 3. **None is ever taken from an agent**: an `agents.detach` of one
   *    is refused, and so is an `agents.attach`. What an agent has
   *    beside these is attached.
   * 4. **A tool template listed here is not deleted** while this
   *    template is.
   *
   * Absent when empty.
   */
  tools: skipEmpty(z.array(z.string())),
};

/** The members every template has, as a get or a list answers it: the same, the `arguments` optional. */
export const shownMembers = {
  ...members,
  /** The template's arguments, where the request said `"arguments": true`. Absent where it said `false`: absent is not shown, and never a template without arguments, which has none. */
  arguments: z.json().optional(),
};

/**
 * A template as an answer carries it: every member of it, the
 * `arguments` only where the request asked for them. Whoever may see
 * the template may see them. Without them it is not the
 * bytes the id is the hash of. An answer's shape alone: a template
 * handed to a create is `template`, whose arguments are required.
 */
export function shown<T extends z.ZodRawShape>(type: z.ZodObject<T>) {
  return z.object({ ...type.shape, ...shownMembers });
}

/**
 * Everything an agent is made from that is the same for every one
 * made from it, with `type` — what the family says of itself — flat
 * among the members: the generic of the Rust, as a function of the
 * type schema. `AgentType` is `"type":"agent"` and nothing beside it,
 * so an agent template is `{"type":"agent",…}`. A tool template is
 * not this shape: it is an `endpoints.tools.templates.Template`,
 * which carries no `type`, so the two hash apart however alike the
 * rest.
 */
export function template<T extends z.ZodRawShape>(type: z.ZodObject<T>) {
  return z.object({ ...type.shape, ...members });
}

/** A template of any type, as `hashed` and `id` take one: what every template has, whatever its `type`. */
export interface Template {
  readonly image: Image;
  readonly [member: string]: unknown;
}

/**
 * The template as its id hashes it: the same, with the image's references
 * absent, and `tools` left out when it is empty, so that an empty list and an
 * absent one are one template.
 */
export function hashed<T extends Template>(template: T): T {
  const { tools, ...rest } = template;
  const present = tools === undefined || (Array.isArray(tools) && tools.length === 0) ? {} : { tools };
  return { ...rest, ...present, image: hashedImage(template.image) } as unknown as T;
}

/** The template's id: sixty-four lowercase hexadecimal characters. */
export function id(template: Template): Promise<string> {
  return sha256(hashed(template));
}
