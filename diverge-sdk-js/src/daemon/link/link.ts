// A link, written and read.

import { z } from "zod";
import { DaemonId } from "../endpoints/daemons/id.js";
import type { Agent as ReferenceAgent } from "../reference/agent.js";
import type { Remote } from "../reference/remote.js";
import { Tab } from "./tab.js";
import { FAMILY, has, Target } from "./target.js";
import { LinkError } from "./error.js";

/** The scheme and what follows it: what every link begins with. */
export const PREFIX = "diverge://";

/** One tab of one thing: see the rules at the head of this folder. */
export const Link = z.strictObject({ target: Target, tab: Tab });
export type Link = z.infer<typeof Link>;

/** A link read, or why the string is none: the `LinkError`, and its message as `why`. */
export type Parsed = { ok: true; link: Link } | { ok: false; why: string; error: LinkError };

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { fatal: true });

/** Whether the byte is written as itself: a letter, a digit, `-`, `.`, `_` or `~`. */
const unreserved = (byte: number) =>
  (byte >= 0x30 && byte <= 0x39) || (byte >= 0x41 && byte <= 0x5a) || (byte >= 0x61 && byte <= 0x7a) || byte === 0x2d || byte === 0x2e || byte === 0x5f || byte === 0x7e;

/** Rule 5: the part, percent-encoded. */
function write(part: string): string {
  let written = "";
  for (const byte of encoder.encode(part)) {
    written += unreserved(byte) ? String.fromCharCode(byte) : `%${byte.toString(16).toUpperCase().padStart(2, "0")}`;
  }
  return written;
}

/** Rule 5: the part a written one is: never empty, every byte unreserved or one of a `%` and two hexadecimal digits, and UTF-8 once read. Anything else is the `part` error. */
function read(written: string): string {
  const refused = () => new LinkError("part", written);
  const bytes: number[] = [];
  for (let at = 0; at < written.length; ) {
    const code = written.charCodeAt(at);
    if (code < 0x80 && unreserved(code)) {
      bytes.push(code);
      at += 1;
      continue;
    }
    const digits = written.slice(at + 1, at + 3);
    if (written[at] !== "%" || !/^[0-9A-Fa-f]{2}$/.test(digits)) throw refused();
    bytes.push(Number.parseInt(digits, 16));
    at += 3;
  }
  if (bytes.length === 0) throw refused();
  try {
    return decoder.decode(new Uint8Array(bytes));
  } catch {
    throw refused();
  }
}

/** Rule 5: the index a written one is: decimal digits alone, with no leading zero but for `0` itself, and no more than a number holds exactly. Anything else is the `index` error. */
function index(written: string): number {
  if (!/^(0|[1-9][0-9]*)$/.test(written)) throw new LinkError("index", written);
  const value = Number(written);
  if (!Number.isSafeInteger(value)) throw new LinkError("index", written);
  return value;
}

/** The one spelling the link has. A link to a tab its kind has not is written all the same, and `parse` does not read it. */
export function format(link: Link): string {
  const { target, tab } = link;
  const named = (() => {
    switch (target.type) {
      case "account":
        return [write(target.issuer), write(target.subject)];
      case "agent":
        return [write(target.template), String(target.index)];
      case "tool":
        return target.agent ? [write(target.template), write(target.agent.template), String(target.agent.index)] : [write(target.template)];
      case "remote_tool": {
        const { daemon, route, agent } = target.remote;
        // The way: the daemon, and after it each daemon the connect
        // is relayed along, each led by a `.`.
        const way = [daemon, ...(route ?? [])].join(".");
        const owner = agent === undefined ? [] : "name" in agent ? [write(agent.name)] : [write(agent.template), String(agent.index)];
        return [write(target.template), way, ...owner];
      }
    }
  })();
  return `${PREFIX}${[FAMILY[target.type], ...named, tab].join("/")}`;
}

/**
 * The target the family's parts name, read in the order the Rust
 * reads them, so that a string wrong two ways is refused for the same
 * one: a `LinkError` thrown for the first part that is not what it
 * must be.
 */
function target(family: string, named: readonly string[]): Target {
  const [first, second, third, fourth] = named as [string, string, string, string];
  switch (family) {
    case "accounts": {
      if (named.length !== 2) throw new LinkError("parts", "accounts");
      const issuer = read(first);
      return { type: "account", issuer, subject: read(second) };
    }
    case "agents": {
      if (named.length !== 2) throw new LinkError("parts", "agents");
      const template = read(first);
      return { type: "agent", template, index: index(second) };
    }
    case "tools": {
      if (named.length === 1) return { type: "tool", template: read(first) };
      if (named.length !== 3) throw new LinkError("parts", "tools");
      const agent = read(second);
      const at = index(third);
      return { type: "tool", template: read(first), agent: { template: agent, index: at } };
    }
    case "remote-tools": {
      let agent: ReferenceAgent | undefined;
      if (named.length === 3) {
        agent = { name: read(third) };
      } else if (named.length === 4) {
        const template = read(third);
        agent = { template, index: index(fourth) };
      } else if (named.length !== 2) {
        throw new LinkError("parts", "remote-tools");
      }
      const hops = second.split(".").map((hop) => {
        const id = DaemonId.safeParse(hop);
        if (!id.success) throw new LinkError("daemon", second);
        return id.data;
      });
      const [daemon, ...route] = hops as [DaemonId, ...DaemonId[]];
      const remote: Remote = { daemon, ...(route.length === 0 ? {} : { route }), ...(agent === undefined ? {} : { agent }) };
      return { type: "remote_tool", template: read(first), remote };
    }
    default:
      throw new LinkError("family", family);
  }
}

/** The link the string is, by the rules, or why it is none. */
export function parse(written: string): Parsed {
  const no = (error: LinkError): Parsed => ({ ok: false, why: error.message, error });
  if (!written.startsWith(PREFIX)) return no(new LinkError("scheme"));
  const rest = written.slice(PREFIX.length);
  const parts = rest.split("/");
  if (parts.length < 2) return no(new LinkError("family", rest));
  const family = parts[0] as string;
  const last = parts[parts.length - 1] as string;
  let named: Target;
  try {
    named = target(family, parts.slice(1, -1));
  } catch (error) {
    if (error instanceof LinkError) return no(error);
    throw error;
  }
  const tab = Tab.safeParse(last);
  if (!tab.success) return no(new LinkError("tab", last));
  if (!has(named, tab.data)) return no(new LinkError("no_such_tab", family, tab.data));
  return { ok: true, link: { target: named, tab: tab.data } };
}
