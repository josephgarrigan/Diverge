// Who sent a user part, as the sheet names it: never "user", always
// the sender.

import type { daemon, shared } from "@diverge/sdk";
import { ownerId } from "../world/model";

type Creator = daemon.creator.Creator;
type Caller = shared.mcp.attestation.Caller;

/** A template's first eight characters and an index: how a nameless agent is shown. */
const short = (template: string, index: number) => `${template.slice(0, 8)} #${index}`;

/** A tool's key as a sender: its template and whose it is (`ownerId`), which together name it. */
const toolKey = (tool: { template: string; owner: daemon.key.Owner }) => `tool:${tool.template}:${ownerId(tool.owner)}`;

/** What a sender is called, and the colour class its label wears. */
export type Sender = { key: string; label: string; tone: "account" | "agent" | "tool" };

/**
 * The sender of a user part.
 *
 * The rules:
 *
 * 1. A client is its subject.
 * 2. An agent is its name, else its template's first eight characters
 *    and its index.
 * 3. A tool is its image's name, found by its template's id in
 *    `images`, else its template's first eight characters. A tool has
 *    no name of its own.
 * 4. The key is the sender's identity, never its label: two senders
 *    with one label are still two.
 */
export function sender(creator: Creator, images: Map<string, string>): Sender {
  switch (creator.type) {
    case "client":
      return { key: `client:${creator.identity.issuer}:${creator.identity.subject}`, label: creator.identity.subject, tone: "account" };
    case "agent":
      return { key: `agent:${creator.template}:${creator.index}`, label: creator.name ?? short(creator.template, creator.index), tone: "agent" };
    case "tool":
      return { key: toolKey(creator), label: images.get(creator.template) ?? creator.template.slice(0, 8), tone: "tool" };
  }
}

/**
 * Who asked a tool, as the daemon attests it: an agent is its name,
 * else its template's first eight characters and its index; a client
 * its subject; a tool its template's first eight characters;
 * the public, calling at a URL the tool is exposed at, is `public`,
 * and every such caller is the one sender. The key is the caller's
 * identity, as `sender`'s is, so an agent asking and the same agent
 * sending read as one.
 */
export function caller(who: Caller): Sender {
  switch (who.kind) {
    case "agent":
      return { key: `agent:${who.template}:${who.index}`, label: who.name ?? short(who.template, who.index), tone: "agent" };
    case "client":
      return { key: `client:${who.identity.issuer}:${who.identity.subject}`, label: who.identity.subject, tone: "account" };
    case "tool":
      return { key: toolKey(who.tool), label: who.tool.template.slice(0, 8), tone: "tool" };
    case "public":
      return { key: "public", label: "public", tone: "account" };
  }
}

