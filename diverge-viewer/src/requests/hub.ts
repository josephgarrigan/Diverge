// The requests made of us, on every civilization a tab shows: listed and
// followed, kept while they stand, and answered.

import { civilization } from "@diverge/sdk";
import { handle, relayed, type Route } from "../lib/wire";
import { refused, unanswered } from "../lib/words";

/** A content block, as a request and an answer carry them. */
export type Block = { type: string } & Record<string, unknown>;

/** Who made a request, as the civilization names a party. */
export type From = civilization.creator.Creator;

/** One request standing: which tab it came in on, who made it, what it says, and when it came. */
export type Asked = {
  /** The tab's key and the request's id: unique across tabs. */
  key: string;
  id: string;
  tab: string;
  /** The tab's name, as the strip shows it. */
  label: string;
  from: From;
  request: Block[];
  /** Whether it takes an answer. */
  respondable: boolean;
  at: Date;
  /** An answer is on its way. */
  answering: boolean;
};

/** How a tab's list stands: followed, or why it is not. */
export type Hearing = { kind: "listening" } | { kind: "failed"; why: string };

/** How long after a list ends the next is opened, in milliseconds: the pause the civilization's own dials take. */
const AGAIN = 5000;

type Listener = { label: string; route: Route; stopped: boolean; cancel: { cancel(): Promise<void> } | null };

const listeners = new Map<string, Listener>();
const asked = new Map<string, Asked>();
const hearing = new Map<string, Hearing>();
const told = new Set<() => void>();
const came = new Set<(request: Asked) => void>();

/** The tools' image names each open board knows, by the board's key and then by the tool's template id: what a tool that made a request is called. */
const named = new Map<string, Map<string, string>>();
const NO_NAMES: ReadonlyMap<string, string> = new Map();

const say = () => {
  for (const heard of told) heard();
};

/** Every request standing, newest first. */
export const standing = (): Asked[] => [...asked.values()].sort((a, b) => b.at.getTime() - a.at.getTime());

/** How each open tab's list stands, by the tab's key. */
export const heard = (): ReadonlyMap<string, Hearing> => hearing;

/** Be told whenever the requests standing, or how a tab's list stands, change; returns how to stop. */
export function watch(changed: () => void): () => void {
  told.add(changed);
  return () => told.delete(changed);
}

/** Be told each request as it comes in; returns how to stop. */
export function arriving(arrived: (request: Asked) => void): () => void {
  came.add(arrived);
  return () => came.delete(arrived);
}

/**
 * A board says the tools' image names it knows now (`Model.images`),
 * for the requests that came in on its tab to name their makers by.
 * Whoever watches is told only where a name was added, changed or
 * taken: a board says them at every change of its lists, and most
 * change no name.
 */
export function naming(tab: string, images: ReadonlyMap<string, string>): void {
  const had = named.get(tab);
  const same = had !== undefined && had.size === images.size && [...images].every(([template, name]) => had.get(template) === name);
  if (same) return;
  named.set(tab, new Map(images));
  say();
}

/** The tools' image names the board `tab` knows, by template id: none where the board has said none yet. */
export const namesOf = (tab: string): ReadonlyMap<string, string> => named.get(tab) ?? NO_NAMES;

/** Every request of `tab` gone from the list. */
const drop = (tab: string) => {
  for (const [key, request] of asked) if (request.tab === tab) asked.delete(key);
};

/**
 * Follow the requests made of us on the civilization `route` reaches, for the
 * tab `tab`, named `label`: its `requests list`, kept open.
 *
 * The rules:
 *
 * 1. One list for each tab open, on the civilization it shows: Home on our
 *    own, a civilization's tab through its route. Every list of a party is
 *    sent the same requests, whoever else lists as us there — another
 *    tab that reaches the same civilization, another viewer, the command
 *    line — so two tabs that reach one civilization as one account each show
 *    a request made of it; answered on one, it is removed on the other.
 * 2. Each request added is kept, and told (`arriving`) the first time;
 *    each changed is kept as it now is; each removed is dropped.
 * 3. A list that ends — refused, or its connection gone — is opened
 *    again `AGAIN` later, for as long as the tab is open. What it held
 *    is kept meanwhile, and the next list says again what still
 *    stands: what it does not tell before its `listed` is dropped
 *    there.
 * 4. `unlisten` cancels the list and drops what it held.
 */
export function listen(tab: string, label: string, route: Route): void {
  if (listeners.has(tab)) return;
  const listener: Listener = { label, route, stopped: false, cancel: null };
  listeners.set(tab, listener);
  const list = civilization.endpoints.requests.list;
  void (async () => {
    while (!listener.stopped) {
      let why = "the list ended";
      // Rule 3: the ids told again before `listed`.
      const told = new Set<string>();
      let listed = false;
      try {
        const [stream, cancel] = await list.client.execute(handle, { ...relayed(route) });
        listener.cancel = cancel;
        if (listener.stopped) {
          await cancel.cancel();
          return;
        }
        for await (const frame of stream) {
          if (listener.stopped) return;
          if (frame === "unauthorized") {
            why = "this account is not authorized to list requests here";
            continue;
          }
          if (typeof frame === "object" && "unauthorized_with_error" in frame) {
            why = unanswered(frame);
            continue;
          }
          if (typeof frame === "object" && "unauthorized_with_message" in frame) {
            why = refused(frame);
            continue;
          }
          if (typeof frame === "object" && "error" in frame) {
            why = "the civilization could not list the requests";
            continue;
          }
          const change = list.server.response.change(frame);
          if (change === null) continue;
          if (change.kind === "listed") {
            // Rule 3.
            listed = true;
            for (const [key, request] of asked) if (request.tab === tab && !told.has(request.id)) asked.delete(key);
            hearing.set(tab, { kind: "listening" });
            say();
            continue;
          }
          const key = `${tab} ${change.item.id}`;
          if (change.kind === "removed") {
            asked.delete(key);
            say();
            continue;
          }
          // Rule 2.
          if (!listed) told.add(change.item.id);
          const had = asked.get(key);
          const request: Asked = { key, id: change.item.id, tab, label, from: change.item.from, request: change.item.request as Block[], respondable: change.item.respondable, at: new Date(change.item.created), answering: had?.answering ?? false };
          asked.set(key, request);
          say();
          if (had === undefined) for (const arrived of came) arrived(request);
        }
      } catch (error) {
        why = error instanceof Error ? error.message : String(error);
      }
      if (listener.stopped) return;
      // Rule 3.
      listener.cancel = null;
      hearing.set(tab, { kind: "failed", why });
      say();
      await new Promise((resolve) => setTimeout(resolve, AGAIN));
    }
  })();
}

/** Rule 4 of `listen`. */
export function unlisten(tab: string): void {
  const listener = listeners.get(tab);
  if (!listener) return;
  listener.stopped = true;
  void listener.cancel?.cancel().catch(() => undefined);
  listeners.delete(tab);
  hearing.delete(tab);
  named.delete(tab);
  drop(tab);
  say();
}

/** A request put aside: gone from the list, and not answered. The civilization still holds it for whoever else it was made of. */
export function dismiss(key: string): void {
  if (asked.delete(key)) say();
}

/**
 * Answer the request `key` with `text` (`requests respond`, on the
 * civilization its tab shows): whether the answer was taken.
 *
 * Taken, the request is ours and is dropped. Not taken — another
 * answered first, or it was taken back — it is dropped all the same:
 * there is nothing left to answer. An answer that could not be put
 * leaves the request standing, and says why. A request that takes no
 * answer is given none: nothing is put, and it stands.
 */
export async function answer(key: string, text: string): Promise<{ taken: boolean } | { failed: string }> {
  const request = asked.get(key);
  const listener = request ? listeners.get(request.tab) : undefined;
  if (!request || !listener) return { failed: "the request is no longer standing" };
  if (!request.respondable) return { failed: "the request takes no answer" };
  request.answering = true;
  say();
  try {
    const answered = await civilization.endpoints.requests.respond.client.execute(handle, { id: request.id, response: [{ type: "text", text }], ...relayed(listener.route) });
    if (answered === "responded" || answered === "not_found") {
      asked.delete(key);
      say();
      return { taken: answered === "responded" };
    }
    request.answering = false;
    say();
    if (answered === "not_respondable") return { failed: "the request takes no answer" };
    if (answered === "unauthorized") return { failed: "this account is not authorized to answer here" };
    if ("unauthorized_with_error" in answered) return { failed: unanswered(answered) };
    if ("unauthorized_with_message" in answered) return { failed: refused(answered) };
    return { failed: "the civilization could not take the answer" };
  } catch (error) {
    request.answering = false;
    say();
    return { failed: error instanceof Error ? error.message : String(error) };
  }
}
