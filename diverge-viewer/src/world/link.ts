// Which entity on a board a link names.

import type { Link } from "../lib/links";
import type { Subject } from "./model";

/**
 * Whether the thing a link names is the one whose log `subject` is.
 *
 * The rules:
 *
 * 1. A link names a thing once and for all, and a board's entities
 *    carry their subjects that way, so the two are compared member
 *    by member; a subject held by name is never the one.
 * 2. An account is the one of its identity, an administrator's among
 *    them.
 * 3. A tool is the one of its template and its owner: the agent the
 *    link names, or nobody in particular where it names none.
 */
export function names(target: Link["target"], subject: Subject): boolean {
  switch (target.type) {
    // Rule 2.
    case "account":
      return subject.type === "account" && subject.issuer === target.issuer && subject.subject === target.subject;
    case "agent":
      return subject.type === "agent" && "template" in subject && subject.template === target.template && subject.index === target.index;
    // Rule 3.
    case "tool": {
      if (subject.type !== "tool" || subject.template !== target.template) return false;
      const owner = subject.owner;
      if (owner === "template") return target.agent === undefined;
      const agent = owner.agent;
      return target.agent !== undefined && "template" in agent && agent.template === target.agent.template && agent.index === target.agent.index;
    }
  }
}
