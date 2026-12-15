// Which entity on a board a link names.

import type { daemon } from "@diverge/sdk";
import type { Link } from "../lib/links";
import { away, type Subject } from "./model";

type Agent = daemon.reference.Agent;

/** Whether two agents are named the same way and are one: by name, or by template and index. */
function sameAgent(a: Agent | undefined, b: Agent | undefined): boolean {
  if (a === undefined || b === undefined) return a === b;
  if ("name" in a) return "name" in b && a.name === b.name;
  return "template" in b && a.template === b.template && a.index === b.index;
}

/** Whether two ways beyond a daemon are one: the same daemons in the same order, an absent one the empty one it is. */
const sameRoute = (a: string[] | undefined, b: string[] | undefined) => (a ?? []).length === (b ?? []).length && (a ?? []).every((id, i) => id === (b ?? [])[i]);

/**
 * Whether the thing a link names is the one whose log `subject` is.
 *
 * The rules:
 *
 * 1. A link names a thing once and for all, and a board's entities
 *    carry their subjects that way, so the two are compared member
 *    by member; a subject held by name is never the one.
 * 2. An account is the one of its identity, an administrator's among
 *    them: the link has one form for both.
 * 3. A tool of this daemon (`tool`) is the one of its template and its
 *    owner: the agent the link names, or nobody in particular where it
 *    names none. Another daemon's tool is never it.
 * 4. Another daemon's tool (`remote_tool`) is the one of its template
 *    whose owner is that daemon: the same daemon, the same way beyond
 *    it, and the same agent there, named the same way, or none.
 */
export function names(target: Link["target"], subject: Subject): boolean {
  switch (target.type) {
    // Rule 2.
    case "account":
      return (subject.type === "account" || subject.type === "admin") && subject.issuer === target.issuer && subject.subject === target.subject;
    case "agent":
      return subject.type === "agent" && "template" in subject && subject.template === target.template && subject.index === target.index;
    // Rule 3.
    case "tool": {
      if (subject.type !== "tool" || subject.template !== target.template) return false;
      const owner = subject.owner;
      if (owner === "template") return target.agent === undefined;
      if (away(owner)) return false;
      const agent = owner.agent;
      return target.agent !== undefined && "template" in agent && agent.template === target.agent.template && agent.index === target.agent.index;
    }
    // Rule 4.
    case "remote_tool": {
      if (subject.type !== "tool" || subject.template !== target.template || !away(subject.owner)) return false;
      const remote = subject.owner.daemon;
      return remote.daemon === target.remote.daemon && sameRoute(remote.route, target.remote.route) && sameAgent(remote.agent, target.remote.agent);
    }
  }
}
